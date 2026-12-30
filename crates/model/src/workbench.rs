//! Pure, GUI-independent command protocol, shortcut chord normalization, and state machines
//! for v0.3 `workbench` controls (`K-031 KitCommandPalette`, `K-032 KitShortcutRecorder`,
//! and shared command invocation across Toolbar, ContextMenu, CommandPalette, and Hotkeys).
//! Zero GUI, I/O, or system clock dependencies (`#![forbid(unsafe_code)]`).

use std::collections::BTreeMap;

// ============================================================================
// Unified Command Protocol (v0.3 B1..B6)
// ============================================================================

/// Execution scope of a registered command (`K-031` / `B1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CommandScope {
    /// Available across all windows unless overridden by a narrower window/panel binding.
    Global,
    /// Scoped to a specific logical `window_id` and its active target.
    #[default]
    Window,
    /// Scoped to an active workbench panel (`target_id`).
    Panel,
    /// Text-editing command (`Copy`/`Cut`/`Paste`/`Undo`/`SelectAll`) taking priority
    /// when a text editor holds focus.
    TextEditor,
}

/// Platform modifier formatting convention (`Apple` = `⌃⌥⇧⌘S`, `Standard` = `Ctrl+Alt+Shift+S`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformStyle {
    Apple,
    Standard,
}

impl PlatformStyle {
    pub const fn current() -> Self {
        if cfg!(target_vendor = "apple") {
            Self::Apple
        } else {
            Self::Standard
        }
    }
}

/// Normalized non-modifier key token for `ShortcutChord` (`K-032`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ShortcutKey {
    Char(char),
    F(u8),
    Enter,
    Space,
    Backspace,
    Delete,
    Escape,
    Tab,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    PageUp,
    PageDown,
}

impl ShortcutKey {
    pub fn canonical_char(ch: char) -> Option<Self> {
        let up = ch.to_ascii_uppercase();
        if up.is_ascii_alphanumeric()
            || matches!(
                up,
                '/' | '.' | ',' | ';' | '\'' | '[' | ']' | '-' | '=' | '\\' | '`'
            )
        {
            Some(Self::Char(up))
        } else {
            None
        }
    }

    pub const fn is_function_key(self) -> bool {
        matches!(self, Self::F(1..=24))
    }

    pub const fn is_reserved_standalone(self) -> bool {
        matches!(self, Self::Escape | Self::Tab)
    }

    pub fn label(self, style: PlatformStyle) -> String {
        match self {
            Self::Char(c) => c.to_ascii_uppercase().to_string(),
            Self::F(n) => format!("F{n}"),
            Self::Enter => match style {
                PlatformStyle::Apple => "↩".to_owned(),
                PlatformStyle::Standard => "Enter".to_owned(),
            },
            Self::Space => "Space".to_owned(),
            Self::Backspace => match style {
                PlatformStyle::Apple => "⌫".to_owned(),
                PlatformStyle::Standard => "Backspace".to_owned(),
            },
            Self::Delete => match style {
                PlatformStyle::Apple => "⌦".to_owned(),
                PlatformStyle::Standard => "Del".to_owned(),
            },
            Self::Escape => "Esc".to_owned(),
            Self::Tab => "Tab".to_owned(),
            Self::ArrowUp => "↑".to_owned(),
            Self::ArrowDown => "↓".to_owned(),
            Self::ArrowLeft => "←".to_owned(),
            Self::ArrowRight => "→".to_owned(),
            Self::Home => "Home".to_owned(),
            Self::End => "End".to_owned(),
            Self::PageUp => "PgUp".to_owned(),
            Self::PageDown => "PgDn".to_owned(),
        }
    }
}

/// Canonical keyboard chord (`primary` maps to `⌘` on Apple and `Ctrl` on Windows/Linux/Web).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShortcutChord {
    /// Platform primary command modifier (`Cmd` on Apple, `Ctrl` on Standard).
    pub primary: bool,
    /// Explicit physical `Control` on Apple when distinct from `Cmd` (folded into `primary` on Standard).
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: ShortcutKey,
}

impl ShortcutChord {
    pub fn new(primary: bool, alt: bool, shift: bool, key: ShortcutKey) -> Self {
        Self {
            primary,
            ctrl: false,
            alt,
            shift,
            key,
        }
    }

    pub fn primary_char(ch: char) -> Option<Self> {
        ShortcutKey::canonical_char(ch).map(|k| Self::new(true, false, false, k))
    }

    pub fn primary_shift_char(ch: char) -> Option<Self> {
        ShortcutKey::canonical_char(ch).map(|k| Self::new(true, false, true, k))
    }

    /// Normalizes platform raw modifiers `(logo_cmd, control, alt, shift)` into a canonical chord.
    pub fn from_platform_modifiers(
        style: PlatformStyle,
        logo_cmd: bool,
        control: bool,
        alt: bool,
        shift: bool,
        key: ShortcutKey,
    ) -> Self {
        match style {
            PlatformStyle::Apple => Self {
                primary: logo_cmd,
                ctrl: control,
                alt,
                shift,
                key,
            },
            PlatformStyle::Standard => Self {
                primary: control || logo_cmd,
                ctrl: false,
                alt,
                shift,
                key,
            },
        }
    }

    pub const fn has_command_modifier(self) -> bool {
        self.primary || self.ctrl || self.alt
    }

    /// Returns `true` for standard text-editor chords (`Primary+C/V/X/A/Z/Y`, bare arrows, `Home`/`End`,
    /// `Backspace`/`Delete`, `Space`, `Enter`) that MUST belong to a focused text input rather than
    /// triggering background workbench commands unless the command explicitly opts in.
    pub const fn is_standard_text_editing_chord(self) -> bool {
        if !self.has_command_modifier() && !self.key.is_function_key() {
            return true;
        }
        if self.primary && !self.ctrl && !self.alt {
            if let ShortcutKey::Char(ch) = self.key {
                if matches!(ch, 'C' | 'V' | 'X' | 'A' | 'Z' | 'Y') {
                    return true;
                }
            }
        }
        false
    }

    pub fn format_for(self, style: PlatformStyle) -> String {
        match style {
            PlatformStyle::Apple => {
                let mut out = String::new();
                if self.ctrl {
                    out.push('⌃');
                }
                if self.alt {
                    out.push('⌥');
                }
                if self.shift {
                    out.push('⇧');
                }
                if self.primary {
                    out.push('⌘');
                }
                out.push_str(&self.key.label(style));
                out
            }
            PlatformStyle::Standard => {
                let mut parts = Vec::with_capacity(4);
                if self.primary || self.ctrl {
                    parts.push("Ctrl".to_owned());
                }
                if self.alt {
                    parts.push("Alt".to_owned());
                }
                if self.shift {
                    parts.push("Shift".to_owned());
                }
                parts.push(self.key.label(style));
                parts.join("+")
            }
        }
    }

    /// Formats live pending modifiers while the user holds modifier keys before pressing a base key.
    pub fn format_pending_modifiers(
        style: PlatformStyle,
        logo_cmd: bool,
        control: bool,
        alt: bool,
        shift: bool,
    ) -> Option<String> {
        if !logo_cmd && !control && !alt && !shift {
            return None;
        }
        match style {
            PlatformStyle::Apple => {
                let mut s = String::new();
                if control {
                    s.push('⌃');
                }
                if alt {
                    s.push('⌥');
                }
                if shift {
                    s.push('⇧');
                }
                if logo_cmd {
                    s.push('⌘');
                }
                s.push('…');
                Some(s)
            }
            PlatformStyle::Standard => {
                let mut parts = Vec::new();
                if control || logo_cmd {
                    parts.push("Ctrl");
                }
                if alt {
                    parts.push("Alt");
                }
                if shift {
                    parts.push("Shift");
                }
                Some(format!("{}+…", parts.join("+")))
            }
        }
    }
}

/// Unified command descriptor shared across Toolbar, ContextMenu, CommandPalette, and Hotkeys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub id: String,
    pub title: String,
    pub group: String,
    pub keywords: String,
    pub scope: CommandScope,
    pub shortcut: Option<ShortcutChord>,
    pub visible: bool,
    pub enabled: bool,
    pub disabled_reason: Option<String>,
    /// When `false` (default), standard text-editing shortcuts yield to a focused text editor.
    pub allow_in_text_input: bool,
}

impl CommandSpec {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            group: "General".to_owned(),
            keywords: String::new(),
            scope: CommandScope::Window,
            shortcut: None,
            visible: true,
            enabled: true,
            disabled_reason: None,
            allow_in_text_input: false,
        }
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    pub fn with_keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }

    pub fn with_scope(mut self, scope: CommandScope) -> Self {
        self.scope = scope;
        self
    }

    pub fn with_shortcut(mut self, shortcut: ShortcutChord) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    pub fn with_shortcut_opt(mut self, shortcut: Option<ShortcutChord>) -> Self {
        self.shortcut = shortcut;
        self
    }

    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn with_enabled(mut self, enabled: bool, reason: Option<String>) -> Self {
        self.enabled = enabled;
        self.disabled_reason = if enabled { None } else { reason };
        self
    }

    pub fn disabled(mut self, reason: impl Into<String>) -> Self {
        self.enabled = false;
        self.disabled_reason = Some(reason.into());
        self
    }

    pub fn allow_while_editing(mut self, allow: bool) -> Self {
        self.allow_in_text_input = allow;
        self
    }
}

/// Canonical single-intent payload emitted identically by Toolbar, ContextMenu,
/// CommandPalette, and keyboard shortcuts: `Invoke(command_id, target_id, window_id)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandInvoke {
    pub command_id: String,
    pub target_id: String,
    pub window_id: String,
}

impl CommandInvoke {
    pub fn new(
        command_id: impl Into<String>,
        target_id: impl Into<String>,
        window_id: impl Into<String>,
    ) -> Self {
        Self {
            command_id: command_id.into(),
            target_id: target_id.into(),
            window_id: window_id.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandReject {
    UnknownCommand(String),
    Hidden(String),
    Disabled {
        command_id: String,
        reason: Option<String>,
    },
    BlockedByIme,
    BlockedByRecorder,
    YieldedToTextEditor,
    NoMatchingShortcut,
}

/// Window-aware command registry supporting per-window target binding overrides so two windows
/// sharing the same shortcut (`⌘S`) dispatch cleanly to their own active targets without conflict.
#[derive(Clone, Debug, Default)]
pub struct CommandRegistry {
    commands: Vec<CommandSpec>,
    /// Optional per-window `(window_id, chord) -> (command_id, target_id)` overrides.
    window_chord_targets: BTreeMap<(String, ShortcutChord), (String, String)>,
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_commands(&mut self, specs: Vec<CommandSpec>) {
        let mut deduped: Vec<CommandSpec> = Vec::with_capacity(specs.len());
        for spec in specs {
            if spec.id.trim().is_empty() {
                continue;
            }
            if let Some(existing) = deduped.iter_mut().find(|c| c.id == spec.id) {
                *existing = spec;
            } else {
                deduped.push(spec);
            }
        }
        self.commands = deduped;
    }

    pub fn upsert(&mut self, spec: CommandSpec) {
        if spec.id.trim().is_empty() {
            return;
        }
        if let Some(existing) = self.commands.iter_mut().find(|c| c.id == spec.id) {
            *existing = spec;
        } else {
            self.commands.push(spec);
        }
    }

    pub fn commands(&self) -> &[CommandSpec] {
        &self.commands
    }

    pub fn get(&self, command_id: &str) -> Option<&CommandSpec> {
        self.commands.iter().find(|c| c.id == command_id)
    }

    pub fn set_enabled(&mut self, command_id: &str, enabled: bool, reason: Option<String>) -> bool {
        let Some(cmd) = self.commands.iter_mut().find(|c| c.id == command_id) else {
            return false;
        };
        cmd.enabled = enabled;
        cmd.disabled_reason = if enabled { None } else { reason };
        true
    }

    pub fn set_shortcut(&mut self, command_id: &str, shortcut: Option<ShortcutChord>) -> bool {
        let Some(cmd) = self.commands.iter_mut().find(|c| c.id == command_id) else {
            return false;
        };
        cmd.shortcut = shortcut;
        true
    }

    /// Binds a `(window_id, chord)` pair to `(command_id, target_id)` for multi-window scope isolation.
    pub fn bind_window_shortcut(
        &mut self,
        window_id: impl Into<String>,
        chord: ShortcutChord,
        command_id: impl Into<String>,
        target_id: impl Into<String>,
    ) {
        self.window_chord_targets.insert(
            (window_id.into(), chord),
            (command_id.into(), target_id.into()),
        );
    }

    pub fn clear_window_shortcuts(&mut self, window_id: &str) {
        self.window_chord_targets
            .retain(|(wid, _), _| wid != window_id);
    }

    /// Checks if `chord` conflicts with another visible command (excluding `ignore_command_id`).
    pub fn find_conflict(
        &self,
        chord: ShortcutChord,
        ignore_command_id: Option<&str>,
    ) -> Option<&CommandSpec> {
        self.commands.iter().find(|c| {
            c.visible && c.shortcut == Some(chord) && ignore_command_id.is_none_or(|ig| c.id != ig)
        })
    }

    /// Validates live visibility & enabled state at invocation time and produces the canonical
    /// `CommandInvoke(command_id, target_id, window_id)` intent.
    pub fn try_invoke(
        &self,
        command_id: &str,
        target_id: impl Into<String>,
        window_id: impl Into<String>,
    ) -> Result<CommandInvoke, CommandReject> {
        let Some(cmd) = self.get(command_id) else {
            return Err(CommandReject::UnknownCommand(command_id.to_owned()));
        };
        if !cmd.visible {
            return Err(CommandReject::Hidden(cmd.id.clone()));
        }
        if !cmd.enabled {
            return Err(CommandReject::Disabled {
                command_id: cmd.id.clone(),
                reason: cmd.disabled_reason.clone(),
            });
        }
        Ok(CommandInvoke::new(cmd.id.clone(), target_id, window_id))
    }

    /// Resolves a keyboard shortcut in a specific window, respecting:
    /// 1. Active `ShortcutRecorder` capture (`recorder_active == true` -> `BlockedByRecorder`).
    /// 2. Active IME composition (`ime_composing == true` -> `BlockedByIme`).
    /// 3. Focused text editor precedence (`text_editing_focused == true` yields standard editing
    ///    chords unless `cmd.scope == CommandScope::TextEditor || cmd.allow_in_text_input`).
    /// 4. Per-window `(window_id, chord)` target override before global command shortcut lookup.
    pub fn resolve_shortcut(
        &self,
        chord: ShortcutChord,
        window_id: &str,
        active_target_id: &str,
        text_editing_focused: bool,
        ime_composing: bool,
        recorder_active: bool,
    ) -> Result<CommandInvoke, CommandReject> {
        if recorder_active {
            return Err(CommandReject::BlockedByRecorder);
        }
        if ime_composing {
            return Err(CommandReject::BlockedByIme);
        }

        let (cmd, resolved_target) = if let Some((cid, tid)) = self
            .window_chord_targets
            .get(&(window_id.to_owned(), chord))
        {
            let Some(c) = self.get(cid) else {
                return Err(CommandReject::UnknownCommand(cid.clone()));
            };
            (c, tid.as_str())
        } else {
            // If text editor is focused and there is a TextEditor-scoped command matching `chord`,
            // prefer it over Window/Global commands!
            let editor_match = if text_editing_focused {
                self.commands.iter().find(|c| {
                    c.visible && c.shortcut == Some(chord) && c.scope == CommandScope::TextEditor
                })
            } else {
                None
            };
            let matched = editor_match.or_else(|| {
                self.commands
                    .iter()
                    .find(|c| c.visible && c.shortcut == Some(chord))
            });
            let Some(c) = matched else {
                return Err(CommandReject::NoMatchingShortcut);
            };
            (c, active_target_id)
        };

        if text_editing_focused
            && cmd.scope != CommandScope::TextEditor
            && !cmd.allow_in_text_input
            && chord.is_standard_text_editing_chord()
        {
            return Err(CommandReject::YieldedToTextEditor);
        }

        self.try_invoke(&cmd.id, resolved_target, window_id)
    }
}

// ============================================================================
// K-031 KitCommandPalette — Search, Grouping, Highlight & Live Disabled Guard
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommandPaletteMetrics {
    pub width_px: u16,
    pub radius_px: u8,
    pub outer_pad_px: u8,
    pub input_height_px: u8,
    pub input_radius_px: u8,
    pub list_max_height_px: u16,
    pub group_heading_font_px: f32,
    pub item_height_px: u8,
    pub item_radius_px: u8,
    pub item_pad_x_px: u8,
    pub item_gap_px: u8,
    pub item_font_px: f32,
    pub shortcut_font_px: f32,
    pub empty_pad_y_px: u8,
}

impl CommandPaletteMetrics {
    pub const TEMPLATE: &'static str = "KitCommandPalette";
    pub const DEFAULT: Self = Self {
        width_px: 480,
        radius_px: 12,
        outer_pad_px: 4,
        input_height_px: 32,
        input_radius_px: 8,
        list_max_height_px: 288,
        group_heading_font_px: 12.0,
        item_height_px: 32,
        item_radius_px: 8,
        item_pad_x_px: 8,
        item_gap_px: 8,
        item_font_px: 14.0,
        shortcut_font_px: 12.0,
        empty_pad_y_px: 24,
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteRow {
    GroupHeader(String),
    Command {
        id: String,
        title: String,
        shortcut_text: String,
        enabled: bool,
        disabled_reason: Option<String>,
        highlighted: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteEscapeDecision {
    YieldToIme,
    ClosePalette,
    NotOpen,
}

/// Pure state machine for `K-031 KitCommandPalette`.
#[derive(Clone, Debug, Default)]
pub struct CommandPaletteState {
    open: bool,
    query: String,
    highlighted_id: Option<String>,
    window_id: String,
    target_id: String,
}

impl CommandPaletteState {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn highlighted_id(&self) -> Option<&str> {
        self.highlighted_id.as_deref()
    }

    pub fn window_id(&self) -> &str {
        &self.window_id
    }

    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    pub fn set_context(&mut self, window_id: impl Into<String>, target_id: impl Into<String>) {
        self.window_id = window_id.into();
        self.target_id = target_id.into();
    }

    pub fn open(
        &mut self,
        registry: &CommandRegistry,
        window_id: impl Into<String>,
        target_id: impl Into<String>,
    ) {
        self.open = true;
        self.query.clear();
        self.window_id = window_id.into();
        self.target_id = target_id.into();
        self.highlighted_id = None;
        self.reconcile_highlight(registry, false);
    }

    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.highlighted_id = None;
    }

    pub fn set_query(&mut self, registry: &CommandRegistry, query: &str) {
        self.query.clear();
        self.query.push_str(query);
        self.reconcile_highlight(registry, false);
    }

    /// Returns visible commands matching `self.query` across `title`, `group`, `id`, and `keywords`,
    /// ordered by group first-appearance so groups stay contiguous.
    pub fn filtered_commands<'a>(&self, registry: &'a CommandRegistry) -> Vec<&'a CommandSpec> {
        let needle = self.query.trim().to_lowercase();
        let matching: Vec<&CommandSpec> = registry
            .commands()
            .iter()
            .filter(|c| {
                if !c.visible {
                    return false;
                }
                if needle.is_empty() {
                    return true;
                }
                c.title.to_lowercase().contains(&needle)
                    || c.group.to_lowercase().contains(&needle)
                    || c.id.to_lowercase().contains(&needle)
                    || c.keywords.to_lowercase().contains(&needle)
            })
            .collect();

        let mut group_order: Vec<&str> = Vec::new();
        for cmd in &matching {
            if !group_order.contains(&cmd.group.as_str()) {
                group_order.push(cmd.group.as_str());
            }
        }
        let mut grouped = Vec::with_capacity(matching.len());
        for grp in group_order {
            for cmd in &matching {
                if cmd.group == grp {
                    grouped.push(*cmd);
                }
            }
        }
        grouped
    }

    pub fn rows(&self, registry: &CommandRegistry, style: PlatformStyle) -> Vec<PaletteRow> {
        let cmds = self.filtered_commands(registry);
        let mut out = Vec::with_capacity(cmds.len() + 4);
        let mut last_group: Option<&str> = None;
        for cmd in cmds {
            if last_group != Some(cmd.group.as_str()) {
                last_group = Some(cmd.group.as_str());
                if !cmd.group.trim().is_empty() {
                    out.push(PaletteRow::GroupHeader(cmd.group.clone()));
                }
            }
            let shortcut_text = cmd
                .shortcut
                .map_or_else(String::new, |ch| ch.format_for(style));
            out.push(PaletteRow::Command {
                id: cmd.id.clone(),
                title: cmd.title.clone(),
                shortcut_text,
                enabled: cmd.enabled,
                disabled_reason: cmd.disabled_reason.clone(),
                highlighted: self.highlighted_id.as_deref() == Some(cmd.id.as_str()),
            });
        }
        out
    }

    /// Reconciles `highlighted_id` against current filtered commands.
    /// When `preserve_disabled_if_current` is `true` (used when registry mutates while open!),
    /// a currently highlighted command that just became disabled keeps its highlight slot so the
    /// user sees why it is disabled, while `execute_highlighted` strictly refuses to execute it!
    pub fn reconcile_highlight(
        &mut self,
        registry: &CommandRegistry,
        preserve_disabled_if_current: bool,
    ) {
        let cmds = self.filtered_commands(registry);
        if let Some(cur) = self.highlighted_id.as_deref() {
            if cmds
                .iter()
                .any(|c| c.id == cur && (c.enabled || preserve_disabled_if_current))
            {
                return;
            }
        }
        self.highlighted_id = cmds.iter().find(|c| c.enabled).map(|c| c.id.clone());
    }

    pub fn set_highlighted_id(&mut self, registry: &CommandRegistry, id: &str) -> bool {
        let cmds = self.filtered_commands(registry);
        if cmds.iter().any(|c| c.id == id && c.enabled) {
            self.highlighted_id = Some(id.to_owned());
            true
        } else {
            false
        }
    }

    pub fn step_highlight(
        &mut self,
        registry: &CommandRegistry,
        delta: isize,
        ime_composing: bool,
    ) -> bool {
        if !self.open || ime_composing {
            return false;
        }
        let enabled_ids: Vec<&str> = self
            .filtered_commands(registry)
            .into_iter()
            .filter(|c| c.enabled)
            .map(|c| c.id.as_str())
            .collect();
        if enabled_ids.is_empty() {
            self.highlighted_id = None;
            return false;
        }
        let next = match self
            .highlighted_id
            .as_deref()
            .and_then(|cur| enabled_ids.iter().position(|&id| id == cur))
        {
            Some(idx) => {
                let len = enabled_ids.len() as isize;
                let wrapped = (idx as isize + delta).rem_euclid(len) as usize;
                enabled_ids[wrapped]
            }
            None => {
                if delta >= 0 {
                    enabled_ids[0]
                } else {
                    enabled_ids[enabled_ids.len() - 1]
                }
            }
        };
        let changed = self.highlighted_id.as_deref() != Some(next);
        self.highlighted_id = Some(next.to_owned());
        changed
    }

    pub fn jump_boundary(
        &mut self,
        registry: &CommandRegistry,
        to_end: bool,
        ime_composing: bool,
    ) -> bool {
        if !self.open || ime_composing {
            return false;
        }
        let enabled_ids: Vec<&str> = self
            .filtered_commands(registry)
            .into_iter()
            .filter(|c| c.enabled)
            .map(|c| c.id.as_str())
            .collect();
        let Some(&pick) = (if to_end {
            enabled_ids.last()
        } else {
            enabled_ids.first()
        }) else {
            self.highlighted_id = None;
            return false;
        };
        let changed = self.highlighted_id.as_deref() != Some(pick);
        self.highlighted_id = Some(pick.to_owned());
        changed
    }

    pub fn on_escape(&mut self, ime_composing: bool) -> PaletteEscapeDecision {
        if !self.open {
            return PaletteEscapeDecision::NotOpen;
        }
        if ime_composing {
            return PaletteEscapeDecision::YieldToIme;
        }
        self.close();
        PaletteEscapeDecision::ClosePalette
    }

    /// Executes the currently highlighted command against the LIVE `registry`.
    /// - Never executes during IME composition (`BlockedByIme`).
    /// - Re-checks `visible && enabled` on `registry` so a command that became disabled AFTER
    ///   being highlighted is rejected with `CommandReject::Disabled` and keeps the palette open!
    pub fn execute_highlighted(
        &mut self,
        registry: &CommandRegistry,
        ime_composing: bool,
    ) -> Result<CommandInvoke, CommandReject> {
        if ime_composing {
            return Err(CommandReject::BlockedByIme);
        }
        let Some(id) = self.highlighted_id.clone() else {
            return Err(CommandReject::UnknownCommand(String::new()));
        };
        self.execute_by_id(registry, &id, ime_composing)
    }

    pub fn execute_by_id(
        &mut self,
        registry: &CommandRegistry,
        command_id: &str,
        ime_composing: bool,
    ) -> Result<CommandInvoke, CommandReject> {
        if ime_composing {
            return Err(CommandReject::BlockedByIme);
        }
        let invoke =
            registry.try_invoke(command_id, self.target_id.clone(), self.window_id.clone())?;
        self.close();
        Ok(invoke)
    }
}

// ============================================================================
// K-032 KitShortcutRecorder — Chord Capture, Platform Display & Conflict Gate
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShortcutRecorderMetrics {
    pub height_px: u8,
    pub radius_px: u8,
    pub pad_x_px: u8,
    pub gap_px: u8,
    pub keycap_height_px: u8,
    pub keycap_radius_px: u8,
    pub keycap_pad_x_px: u8,
    pub font_px: f32,
    pub keycap_font_px: f32,
}

impl ShortcutRecorderMetrics {
    pub const TEMPLATE: &'static str = "KitShortcutRecorder";
    pub const DEFAULT: Self = Self {
        height_px: 32,
        radius_px: 10,
        pad_x_px: 10,
        gap_px: 8,
        keycap_height_px: 22,
        keycap_radius_px: 6,
        keycap_pad_x_px: 7,
        font_px: 14.0,
        keycap_font_px: 12.0,
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutConflict {
    pub candidate: ShortcutChord,
    pub conflicting_command_id: String,
    pub conflicting_title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecorderRejectReason {
    RepeatIgnored,
    ModifierOnlyPreview,
    RequiresModifier,
    ReservedKey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecorderKeyOutcome {
    Ignored(RecorderRejectReason),
    PendingModifiers(String),
    Rejected(RecorderRejectReason),
    Cancelled,
    ConflictDetected(ShortcutConflict),
    Committed(Option<ShortcutChord>),
}

/// Pure state machine for `K-032 KitShortcutRecorder`:
/// - Separates committed `current`, `default_chord`, live `recording` mode, `pending_modifiers`
///   preview, and `pending_conflict` awaiting host/user decision (`override` / `cancel` / `retry`).
/// - Intercepts chords while `is_capturing() == true` so recording an existing Save shortcut
///   (`⌘S` / `Ctrl+S`) NEVER invokes the Save command!
/// - Cancels cleanly on `Escape` or focus blur (`on_blur`), restoring `current` unmodified.
#[derive(Clone, Debug)]
pub struct ShortcutRecorderState {
    command_id: String,
    default_chord: Option<ShortcutChord>,
    current: Option<ShortcutChord>,
    recording: bool,
    pending_modifiers: Option<String>,
    pending_conflict: Option<ShortcutConflict>,
    last_rejection: Option<RecorderRejectReason>,
}

impl Default for ShortcutRecorderState {
    fn default() -> Self {
        Self::new("", None, None)
    }
}

impl ShortcutRecorderState {
    pub fn new(
        command_id: impl Into<String>,
        default_chord: Option<ShortcutChord>,
        current: Option<ShortcutChord>,
    ) -> Self {
        Self {
            command_id: command_id.into(),
            default_chord,
            current,
            recording: false,
            pending_modifiers: None,
            pending_conflict: None,
            last_rejection: None,
        }
    }

    pub fn command_id(&self) -> &str {
        &self.command_id
    }

    pub fn set_command_id(&mut self, command_id: impl Into<String>) {
        self.command_id = command_id.into();
    }

    pub fn default_chord(&self) -> Option<ShortcutChord> {
        self.default_chord
    }

    pub fn set_default_chord(&mut self, chord: Option<ShortcutChord>) {
        self.default_chord = chord;
    }

    pub fn current(&self) -> Option<ShortcutChord> {
        self.current
    }

    /// Echo-free programmatic setter.
    pub fn set_current(&mut self, chord: Option<ShortcutChord>) {
        self.current = chord;
        self.recording = false;
        self.pending_modifiers = None;
        self.pending_conflict = None;
        self.last_rejection = None;
    }

    pub fn is_recording(&self) -> bool {
        self.recording
    }

    /// True whenever the recorder is actively listening OR holding an unresolved conflict modal/bar,
    /// during which window-level shortcut dispatch MUST NOT fire underlying commands.
    pub fn is_capturing(&self) -> bool {
        self.recording || self.pending_conflict.is_some()
    }

    pub fn pending_conflict(&self) -> Option<&ShortcutConflict> {
        self.pending_conflict.as_ref()
    }

    pub fn last_rejection(&self) -> Option<RecorderRejectReason> {
        self.last_rejection
    }

    pub fn start_recording(&mut self) {
        self.recording = true;
        self.pending_modifiers = None;
        self.pending_conflict = None;
        self.last_rejection = None;
    }

    pub fn cancel_recording(&mut self) -> bool {
        let was_active = self.is_capturing();
        self.recording = false;
        self.pending_modifiers = None;
        self.pending_conflict = None;
        self.last_rejection = None;
        was_active
    }

    /// Discards the conflicting candidate and stays in active recording mode ("另选" / Retry).
    pub fn retry_recording(&mut self) {
        self.pending_conflict = None;
        self.pending_modifiers = None;
        self.last_rejection = None;
        self.recording = true;
    }

    /// Host/user confirms overriding the conflicting shortcut with `pending_conflict.candidate`.
    pub fn confirm_override(&mut self) -> Option<ShortcutChord> {
        let conflict = self.pending_conflict.take()?;
        self.current = Some(conflict.candidate);
        self.recording = false;
        self.pending_modifiers = None;
        self.last_rejection = None;
        Some(conflict.candidate)
    }

    /// Focus loss while recording cancels pending capture without mutating `current`.
    pub fn on_blur(&mut self) -> bool {
        self.cancel_recording()
    }

    pub fn clear(&mut self) -> bool {
        let changed = self.current.is_some() || self.is_capturing();
        self.current = None;
        self.recording = false;
        self.pending_modifiers = None;
        self.pending_conflict = None;
        self.last_rejection = None;
        changed
    }

    pub fn restore_default(&mut self) -> Option<ShortcutChord> {
        self.current = self.default_chord;
        self.recording = false;
        self.pending_modifiers = None;
        self.pending_conflict = None;
        self.last_rejection = None;
        self.current
    }

    /// Updates live modifier preview when modifier keys change without a base key.
    pub fn on_modifier_change(
        &mut self,
        style: PlatformStyle,
        logo_cmd: bool,
        control: bool,
        alt: bool,
        shift: bool,
    ) -> Option<String> {
        if !self.recording || self.pending_conflict.is_some() {
            return None;
        }
        self.pending_modifiers =
            ShortcutChord::format_pending_modifiers(style, logo_cmd, control, alt, shift);
        self.pending_modifiers.clone()
    }

    /// Processes a key-down event during active recording.
    #[allow(clippy::too_many_arguments)]
    pub fn on_key_down(
        &mut self,
        style: PlatformStyle,
        registry: Option<&CommandRegistry>,
        logo_cmd: bool,
        control: bool,
        alt: bool,
        shift: bool,
        base_key: Option<ShortcutKey>,
        is_repeat: bool,
    ) -> RecorderKeyOutcome {
        if !self.recording {
            if self.pending_conflict.is_some()
                && base_key == Some(ShortcutKey::Escape)
                && !is_repeat
            {
                self.cancel_recording();
                return RecorderKeyOutcome::Cancelled;
            }
            return RecorderKeyOutcome::Ignored(RecorderRejectReason::RepeatIgnored);
        }
        if is_repeat {
            return RecorderKeyOutcome::Ignored(RecorderRejectReason::RepeatIgnored);
        }

        let Some(key) = base_key else {
            if let Some(preview) =
                ShortcutChord::format_pending_modifiers(style, logo_cmd, control, alt, shift)
            {
                self.pending_modifiers = Some(preview.clone());
                return RecorderKeyOutcome::PendingModifiers(preview);
            }
            return RecorderKeyOutcome::Ignored(RecorderRejectReason::ModifierOnlyPreview);
        };

        // Bare Escape always cancels recording and restores `current`.
        if key == ShortcutKey::Escape && !logo_cmd && !control && !alt && !shift {
            self.cancel_recording();
            return RecorderKeyOutcome::Cancelled;
        }

        // Bare Tab / Shift+Tab is reserved for keyboard focus navigation and cannot be bound standalone.
        if key == ShortcutKey::Tab && !logo_cmd && !control && !alt {
            self.last_rejection = Some(RecorderRejectReason::ReservedKey);
            self.pending_modifiers = None;
            return RecorderKeyOutcome::Rejected(RecorderRejectReason::ReservedKey);
        }

        let chord =
            ShortcutChord::from_platform_modifiers(style, logo_cmd, control, alt, shift, key);

        if key.is_reserved_standalone() {
            self.last_rejection = Some(RecorderRejectReason::ReservedKey);
            self.pending_modifiers = None;
            return RecorderKeyOutcome::Rejected(RecorderRejectReason::ReservedKey);
        }

        // Non-function keys require at least one command modifier (`Cmd`/`Ctrl`/`Alt`).
        if !chord.has_command_modifier() && !key.is_function_key() {
            self.last_rejection = Some(RecorderRejectReason::RequiresModifier);
            self.pending_modifiers = None;
            return RecorderKeyOutcome::Rejected(RecorderRejectReason::RequiresModifier);
        }

        self.pending_modifiers = None;
        self.last_rejection = None;

        let ignore_id = (!self.command_id.is_empty()).then_some(self.command_id.as_str());
        if let Some(conflict_cmd) = registry.and_then(|r| r.find_conflict(chord, ignore_id)) {
            let conflict = ShortcutConflict {
                candidate: chord,
                conflicting_command_id: conflict_cmd.id.clone(),
                conflicting_title: conflict_cmd.title.clone(),
            };
            self.recording = false;
            self.pending_conflict = Some(conflict.clone());
            return RecorderKeyOutcome::ConflictDetected(conflict);
        }

        self.current = Some(chord);
        self.recording = false;
        RecorderKeyOutcome::Committed(Some(chord))
    }

    pub fn display_badge(&self, style: PlatformStyle) -> String {
        if let Some(conflict) = &self.pending_conflict {
            return format!(
                "{} (Conflicts with {})",
                conflict.candidate.format_for(style),
                conflict.conflicting_title
            );
        }
        if self.recording {
            if let Some(ref mods) = self.pending_modifiers {
                return mods.clone();
            }
            return match self.last_rejection {
                Some(RecorderRejectReason::RequiresModifier) => {
                    "Include ⌘/Ctrl/Alt (or F1–F12)…".to_owned()
                }
                Some(RecorderRejectReason::ReservedKey) => "Reserved key — press chord…".to_owned(),
                _ => "Press shortcut…".to_owned(),
            };
        }
        match self.current {
            Some(ch) => ch.format_for(style),
            None => "Unassigned".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_registry() -> CommandRegistry {
        let mut reg = CommandRegistry::new();
        reg.set_commands(vec![
            CommandSpec::new("file.save", "Save Record")
                .with_group("File")
                .with_keywords("write commit 保存")
                .with_shortcut(ShortcutChord::primary_char('s').unwrap()),
            CommandSpec::new("edit.copy", "Copy Selection")
                .with_group("Edit")
                .with_scope(CommandScope::TextEditor)
                .with_shortcut(ShortcutChord::primary_char('c').unwrap()),
            CommandSpec::new("data.copy_row", "Copy Row JSON")
                .with_group("Data")
                .with_shortcut(ShortcutChord::primary_char('c').unwrap()),
            CommandSpec::new("data.delete", "Delete Row")
                .with_group("Data")
                .disabled("Read-only snapshot"),
            CommandSpec::new("view.refresh", "Refresh Grid")
                .with_group("View")
                .with_shortcut(ShortcutChord::new(false, false, false, ShortcutKey::F(5)))
                .allow_while_editing(true),
        ]);
        reg
    }

    #[test]
    fn command_registry_isolates_two_windows_prioritizes_text_editor_and_blocks_ime() {
        let mut reg = sample_registry();
        let save_chord = ShortcutChord::primary_char('s').unwrap();
        reg.bind_window_shortcut("win-a", save_chord, "file.save", "grid-alpha");
        reg.bind_window_shortcut("win-b", save_chord, "file.save", "grid-beta");

        // Same shortcut in two windows invokes each window's distinct target!
        assert_eq!(
            reg.resolve_shortcut(save_chord, "win-a", "fallback", false, false, false),
            Ok(CommandInvoke::new("file.save", "grid-alpha", "win-a"))
        );
        assert_eq!(
            reg.resolve_shortcut(save_chord, "win-b", "fallback", false, false, false),
            Ok(CommandInvoke::new("file.save", "grid-beta", "win-b"))
        );

        // Active IME composition never loses keys to shortcuts.
        assert_eq!(
            reg.resolve_shortcut(save_chord, "win-a", "grid-alpha", true, true, false),
            Err(CommandReject::BlockedByIme)
        );

        // When a text editor is focused, Primary+C resolves to `edit.copy` (`TextEditor` scope)
        // rather than `data.copy_row`; and if only a Window-scoped Primary+V existed, it yields
        // to the text editor!
        let copy_chord = ShortcutChord::primary_char('c').unwrap();
        assert_eq!(
            reg.resolve_shortcut(copy_chord, "win-a", "editor-1", true, false, false),
            Ok(CommandInvoke::new("edit.copy", "editor-1", "win-a"))
        );
        reg.upsert(
            CommandSpec::new("data.paste_rows", "Paste Rows")
                .with_shortcut(ShortcutChord::primary_char('v').unwrap()),
        );
        let paste_chord = ShortcutChord::primary_char('v').unwrap();
        assert_eq!(
            reg.resolve_shortcut(paste_chord, "win-a", "editor-1", true, false, false),
            Err(CommandReject::YieldedToTextEditor)
        );
        assert_eq!(
            reg.resolve_shortcut(paste_chord, "win-a", "grid-alpha", false, false, false),
            Ok(CommandInvoke::new("data.paste_rows", "grid-alpha", "win-a"))
        );
    }

    #[test]
    fn command_palette_filters_skips_disabled_and_blocks_command_disabled_after_highlight() {
        let mut reg = sample_registry();
        let mut pal = CommandPaletteState::default();
        pal.open(&reg, "win-1", "row-42");
        assert!(pal.is_open());
        assert_eq!(pal.highlighted_id(), Some("file.save"));

        // CJK keyword filtering ("保存") locates `file.save`.
        pal.set_query(&reg, "保存");
        assert_eq!(pal.filtered_commands(&reg).len(), 1);
        assert_eq!(pal.highlighted_id(), Some("file.save"));

        // IME composition blocks highlight stepping, execution, and Escape palette close.
        assert!(!pal.step_highlight(&reg, 1, true));
        assert_eq!(
            pal.execute_highlighted(&reg, true),
            Err(CommandReject::BlockedByIme)
        );
        assert_eq!(pal.on_escape(true), PaletteEscapeDecision::YieldToIme);
        assert!(pal.is_open());

        // Critical boundary: `file.save` becomes disabled AFTER being highlighted!
        assert!(reg.set_enabled("file.save", false, Some("Sync in progress".to_owned())));
        pal.reconcile_highlight(&reg, true);
        assert_eq!(pal.highlighted_id(), Some("file.save"));
        assert_eq!(
            pal.execute_highlighted(&reg, false),
            Err(CommandReject::Disabled {
                command_id: "file.save".to_owned(),
                reason: Some("Sync in progress".to_owned()),
            })
        );
        assert!(
            pal.is_open(),
            "failed disabled execution must not silently commit or close"
        );

        // Re-enabling and executing emits canonical `CommandInvoke` and closes palette.
        assert!(reg.set_enabled("file.save", true, None));
        assert_eq!(
            pal.execute_highlighted(&reg, false),
            Ok(CommandInvoke::new("file.save", "row-42", "win-1"))
        );
        assert!(!pal.is_open());
    }

    #[test]
    fn shortcut_recorder_blocks_save_execution_handles_modifiers_conflicts_blur_clear_and_reset() {
        let reg = sample_registry();
        let default_chord = ShortcutChord::primary_shift_char('p').unwrap();
        assert_eq!(default_chord.format_for(PlatformStyle::Apple), "⇧⌘P");
        assert_eq!(
            default_chord.format_for(PlatformStyle::Standard),
            "Ctrl+Shift+P"
        );

        let mut rec = ShortcutRecorderState::new(
            "workbench.palette",
            Some(default_chord),
            Some(default_chord),
        );
        rec.start_recording();
        assert!(rec.is_capturing());

        // 1. While recording, pressing `⌘S` MUST be blocked from firing `file.save`!
        let save_chord = ShortcutChord::primary_char('s').unwrap();
        assert_eq!(
            reg.resolve_shortcut(
                save_chord,
                "win-1",
                "doc-1",
                false,
                false,
                rec.is_capturing()
            ),
            Err(CommandReject::BlockedByRecorder)
        );

        // 2. Modifier-only press previews without committing; key-repeat is ignored.
        assert_eq!(
            rec.on_key_down(
                PlatformStyle::Apple,
                Some(&reg),
                true,
                false,
                false,
                false,
                None,
                false
            ),
            RecorderKeyOutcome::PendingModifiers("⌘…".to_owned())
        );
        assert_eq!(
            rec.on_key_down(
                PlatformStyle::Apple,
                Some(&reg),
                true,
                false,
                false,
                false,
                Some(ShortcutKey::Char('K')),
                true
            ),
            RecorderKeyOutcome::Ignored(RecorderRejectReason::RepeatIgnored)
        );

        // 3. Bare letter without modifier and reserved bare Tab are rejected explicitly.
        assert_eq!(
            rec.on_key_down(
                PlatformStyle::Apple,
                Some(&reg),
                false,
                false,
                false,
                false,
                Some(ShortcutKey::Char('K')),
                false
            ),
            RecorderKeyOutcome::Rejected(RecorderRejectReason::RequiresModifier)
        );
        assert_eq!(
            rec.on_key_down(
                PlatformStyle::Apple,
                Some(&reg),
                false,
                false,
                false,
                false,
                Some(ShortcutKey::Tab),
                false
            ),
            RecorderKeyOutcome::Rejected(RecorderRejectReason::ReservedKey)
        );
        assert_eq!(rec.current(), Some(default_chord));

        // 4. Recording `⌘S` detects conflict with `file.save`; cancelling keeps original binding!
        let conflict_res = rec.on_key_down(
            PlatformStyle::Apple,
            Some(&reg),
            true,
            false,
            false,
            false,
            Some(ShortcutKey::Char('S')),
            false,
        );
        assert_eq!(
            conflict_res,
            RecorderKeyOutcome::ConflictDetected(ShortcutConflict {
                candidate: save_chord,
                conflicting_command_id: "file.save".to_owned(),
                conflicting_title: "Save Record".to_owned(),
            })
        );
        assert!(
            rec.is_capturing(),
            "unresolved conflict must still block background shortcuts"
        );
        assert!(rec.cancel_recording());
        assert_eq!(rec.current(), Some(default_chord));
        assert!(!rec.is_capturing());

        // 5. Conflict -> Retry ("另选") -> commit non-conflicting `⌘K`!
        rec.start_recording();
        let _ = rec.on_key_down(
            PlatformStyle::Apple,
            Some(&reg),
            true,
            false,
            false,
            false,
            Some(ShortcutKey::Char('S')),
            false,
        );
        rec.retry_recording();
        assert!(rec.is_recording());
        let k_chord = ShortcutChord::primary_char('k').unwrap();
        assert_eq!(
            rec.on_key_down(
                PlatformStyle::Apple,
                Some(&reg),
                true,
                false,
                false,
                false,
                Some(ShortcutKey::Char('K')),
                false
            ),
            RecorderKeyOutcome::Committed(Some(k_chord))
        );
        assert_eq!(rec.current(), Some(k_chord));

        // 6. Blur during active recording cancels cleanly, keeping `⌘K`.
        rec.start_recording();
        assert!(rec.on_blur());
        assert!(!rec.is_capturing());
        assert_eq!(rec.current(), Some(k_chord));

        // 7. Clear & Restore default both produce deterministic results.
        assert!(rec.clear());
        assert_eq!(rec.current(), None);
        assert_eq!(rec.display_badge(PlatformStyle::Standard), "Unassigned");
        assert_eq!(rec.restore_default(), Some(default_chord));
        assert_eq!(rec.current(), Some(default_chord));
    }
}
