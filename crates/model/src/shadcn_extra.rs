//! Pure, `#![forbid(unsafe_code)]`, GUI-independent state machines and validation rules for the
//! complete `shadcn/ui Base` (`v0.6`) component catalog:
//! - `Avatar`: UTF-8 / CJK / Latin initials extraction (`avatar_initials`)
//! - `Accordion` & `Collapsible`: single/multiple disclosure state + roving keyboard focus
//! - `Toggle` & `ToggleGroup`: single/multiple pressed sets + disabled-skipping roving focus
//! - `InputOTP`: N-slot verification input, separator-stripping paste, pattern filter & backspace
//! - `Carousel`: bounded/looping slide index, dynamic count clamp & swipe threshold decision
//! - `Chart`: multi-series Bar/Line/Area domain normalization, legend visibility & hover hit index
//! - `Attachment`: human-readable byte size formatting & upload phase state transitions
//! - `MessageScroller`: streaming stick-to-bottom follow, scroll-up detach & prepend offset anchor
//! - `Trace`: hierarchical reasoning / tool-call / source execution trace expand/collapse & rollup
//! - `Questionnaire`: multi-step single/multi/freeform/skippable flow & draft preservation

use std::collections::BTreeSet;

// ============================================================================
// 1. Avatar UTF-8 / CJK / Latin Initials
// ============================================================================

/// Extracts 1–2 display initials safely across CJK ideographs, Latin words, and leading/trailing
/// whitespace or punctuation without ever splitting UTF-8 codepoints.
pub fn avatar_initials(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "?".to_owned();
    }
    let is_cjk = |c: char| -> bool {
        matches!(
            c as u32,
            0x3400..=0x4DBF
                | 0x4E00..=0x9FFF
                | 0xF900..=0xFAFF
                | 0xAC00..=0xD7AF
                | 0x3040..=0x30FF
        )
    };
    let words: Vec<&str> = trimmed
        .split(|c: char| c.is_whitespace() || matches!(c, '-' | '_' | '.' | '/'))
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return trimmed
            .chars()
            .next()
            .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect());
    }
    let first_alnum = |s: &str| {
        s.chars()
            .find(|c| c.is_alphanumeric())
            .or_else(|| s.chars().next())
    };
    let Some(c0) = first_alnum(words[0]) else {
        return "?".to_owned();
    };
    if is_cjk(c0) {
        return c0.to_string();
    }
    let mut out: String = c0.to_uppercase().collect();
    if words.len() >= 2 {
        if let Some(c1) = first_alnum(words[words.len() - 1]) {
            if !is_cjk(c1) {
                for u in c1.to_uppercase() {
                    out.push(u);
                }
            }
        }
    } else if let Some(c1) = words[0].chars().filter(|c| c.is_alphanumeric()).nth(1) {
        if !is_cjk(c1) {
            for u in c1.to_uppercase() {
                out.push(u);
            }
        }
    }
    out
}

// ============================================================================
// 2. Accordion & Disclosure State Machine
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionMode {
    /// At most one section open at a time; clicking the open section collapses it when `collapsible`.
    #[default]
    Single,
    /// Any number of enabled sections may be open simultaneously.
    Multiple,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionItemSpec {
    pub id: String,
    pub title: String,
    pub body: String,
    pub enabled: bool,
}

#[derive(Clone, Debug)]
pub struct AccordionState {
    pub mode: AccordionMode,
    pub collapsible: bool,
    items: Vec<AccordionItemSpec>,
    open_ids: BTreeSet<String>,
    focused_index: usize,
}

impl Default for AccordionState {
    fn default() -> Self {
        Self {
            mode: AccordionMode::Single,
            collapsible: true,
            items: Vec::new(),
            open_ids: BTreeSet::new(),
            focused_index: 0,
        }
    }
}

impl AccordionState {
    pub fn new(mode: AccordionMode, collapsible: bool, items: Vec<AccordionItemSpec>) -> Self {
        let mut s = Self {
            mode,
            collapsible,
            items,
            open_ids: BTreeSet::new(),
            focused_index: 0,
        };
        s.normalize();
        s
    }

    pub fn items(&self) -> &[AccordionItemSpec] {
        &self.items
    }

    pub fn set_items(&mut self, items: Vec<AccordionItemSpec>) {
        self.items = items;
        self.normalize();
    }

    pub fn is_open(&self, id: &str) -> bool {
        self.open_ids.contains(id)
    }

    pub fn open_ids(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|it| self.open_ids.contains(&it.id))
            .map(|it| it.id.clone())
            .collect()
    }

    /// Zero-echo programmatic update. Preserves mode invariants (`Single` keeps first matching ID).
    pub fn set_open_ids<I, S>(&mut self, ids: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let valid: BTreeSet<&str> = self.items.iter().map(|it| it.id.as_str()).collect();
        self.open_ids.clear();
        for id in ids {
            let s = id.as_ref();
            if valid.contains(s) {
                self.open_ids.insert(s.to_owned());
                if self.mode == AccordionMode::Single {
                    break;
                }
            }
        }
        self.normalize();
    }

    /// User activation on item `id`. Disabled items reject mutation (`false`).
    pub fn toggle_user(&mut self, id: &str) -> bool {
        let Some((idx, item)) = self.items.iter().enumerate().find(|(_, it)| it.id == id) else {
            return false;
        };
        if !item.enabled {
            return false;
        }
        self.focused_index = idx;
        if self.open_ids.contains(id) {
            if self.mode == AccordionMode::Multiple || self.collapsible {
                self.open_ids.remove(id);
                return true;
            }
            false
        } else {
            if self.mode == AccordionMode::Single {
                self.open_ids.clear();
            }
            self.open_ids.insert(id.to_owned());
            true
        }
    }

    pub fn focused_index(&self) -> Option<usize> {
        self.items
            .get(self.focused_index)
            .filter(|it| it.enabled)
            .map(|_| self.focused_index)
            .or_else(|| self.items.iter().position(|it| it.enabled))
    }

    pub fn move_focus(&mut self, delta: isize) -> Option<usize> {
        let enabled_indices: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| it.enabled.then_some(i))
            .collect();
        if enabled_indices.is_empty() {
            return None;
        }
        let cur = self.focused_index().unwrap_or(enabled_indices[0]);
        let pos = enabled_indices.iter().position(|&i| i == cur).unwrap_or(0);
        let next_pos = (pos as isize + delta).rem_euclid(enabled_indices.len() as isize) as usize;
        self.focused_index = enabled_indices[next_pos];
        Some(self.focused_index)
    }

    pub fn focus_edge(&mut self, first: bool) -> Option<usize> {
        let idx = if first {
            self.items.iter().position(|it| it.enabled)
        } else {
            self.items.iter().rposition(|it| it.enabled)
        }?;
        self.focused_index = idx;
        Some(idx)
    }

    fn normalize(&mut self) {
        let valid: BTreeSet<String> = self.items.iter().map(|it| it.id.clone()).collect();
        self.open_ids.retain(|id| valid.contains(id));
        if self.mode == AccordionMode::Single && self.open_ids.len() > 1 {
            if let Some(first) = self
                .items
                .iter()
                .find(|it| self.open_ids.contains(&it.id))
                .map(|it| it.id.clone())
            {
                self.open_ids.clear();
                self.open_ids.insert(first);
            }
        }
        if self.mode == AccordionMode::Single && !self.collapsible && self.open_ids.is_empty() {
            if let Some(first_enabled) = self.items.iter().find(|it| it.enabled) {
                self.open_ids.insert(first_enabled.id.clone());
            }
        }
        if self.focused_index >= self.items.len() {
            self.focused_index = 0;
        }
    }
}

// ============================================================================
// 3. ToggleGroup Single / Multiple Roving State
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleGroupMode {
    #[default]
    Single,
    Multiple,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleGroupItemSpec {
    pub id: String,
    pub label: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ToggleGroupState {
    pub mode: ToggleGroupMode,
    pub allow_empty_single: bool,
    items: Vec<ToggleGroupItemSpec>,
    selected_ids: BTreeSet<String>,
    roving_index: usize,
}

impl ToggleGroupState {
    pub fn new(
        mode: ToggleGroupMode,
        allow_empty_single: bool,
        items: Vec<ToggleGroupItemSpec>,
    ) -> Self {
        let mut s = Self {
            mode,
            allow_empty_single,
            items,
            selected_ids: BTreeSet::new(),
            roving_index: 0,
        };
        s.reconcile();
        s
    }

    pub fn items(&self) -> &[ToggleGroupItemSpec] {
        &self.items
    }

    pub fn set_items(&mut self, items: Vec<ToggleGroupItemSpec>) {
        self.items = items;
        self.reconcile();
    }

    pub fn is_selected(&self, id: &str) -> bool {
        self.selected_ids.contains(id)
    }

    pub fn selected_ids(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|it| self.selected_ids.contains(&it.id))
            .map(|it| it.id.clone())
            .collect()
    }

    pub fn set_selected_ids<I, S>(&mut self, ids: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let valid: BTreeSet<&str> = self.items.iter().map(|it| it.id.as_str()).collect();
        self.selected_ids.clear();
        for id in ids {
            let s = id.as_ref();
            if valid.contains(s) {
                self.selected_ids.insert(s.to_owned());
                if self.mode == ToggleGroupMode::Single {
                    break;
                }
            }
        }
        self.reconcile();
    }

    pub fn toggle_user(&mut self, id: &str) -> bool {
        let Some((idx, item)) = self.items.iter().enumerate().find(|(_, it)| it.id == id) else {
            return false;
        };
        if !item.enabled {
            return false;
        }
        self.roving_index = idx;
        if self.selected_ids.contains(id) {
            if self.mode == ToggleGroupMode::Multiple || self.allow_empty_single {
                self.selected_ids.remove(id);
                return true;
            }
            false
        } else {
            if self.mode == ToggleGroupMode::Single {
                self.selected_ids.clear();
            }
            self.selected_ids.insert(id.to_owned());
            true
        }
    }

    pub fn roving_stop(&self) -> Option<usize> {
        if let Some(item) = self.items.get(self.roving_index) {
            if item.enabled {
                return Some(self.roving_index);
            }
        }
        self.items
            .iter()
            .enumerate()
            .find(|(_, it)| it.enabled && self.selected_ids.contains(&it.id))
            .map(|(i, _)| i)
            .or_else(|| self.items.iter().position(|it| it.enabled))
    }

    pub fn step_roving(&mut self, delta: isize) -> Option<usize> {
        let enabled: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| it.enabled.then_some(i))
            .collect();
        if enabled.is_empty() {
            return None;
        }
        let cur = self.roving_stop().unwrap_or(enabled[0]);
        let pos = enabled.iter().position(|&i| i == cur).unwrap_or(0);
        let next = enabled[(pos as isize + delta).rem_euclid(enabled.len() as isize) as usize];
        self.roving_index = next;
        Some(next)
    }

    fn reconcile(&mut self) {
        let valid: BTreeSet<String> = self.items.iter().map(|it| it.id.clone()).collect();
        self.selected_ids.retain(|id| valid.contains(id));
        if self.mode == ToggleGroupMode::Single && self.selected_ids.len() > 1 {
            if let Some(first) = self
                .items
                .iter()
                .find(|it| self.selected_ids.contains(&it.id))
                .map(|it| it.id.clone())
            {
                self.selected_ids.clear();
                self.selected_ids.insert(first);
            }
        }
        if let Some(sel_idx) = self
            .items
            .iter()
            .position(|it| it.enabled && self.selected_ids.contains(&it.id))
        {
            self.roving_index = sel_idx;
        } else if self.roving_index >= self.items.len()
            || !self
                .items
                .get(self.roving_index)
                .is_some_and(|it| it.enabled)
        {
            self.roving_index = self.items.iter().position(|it| it.enabled).unwrap_or(0);
        }
    }
}

// ============================================================================
// 4. InputOTP Verification Slots State Machine
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpPattern {
    #[default]
    DigitsOnly,
    AlphanumericUpper,
}

impl OtpPattern {
    pub fn filter_char(self, c: char) -> Option<char> {
        match self {
            Self::DigitsOnly => c.is_ascii_digit().then_some(c),
            Self::AlphanumericUpper => {
                if c.is_ascii_alphanumeric() {
                    Some(c.to_ascii_uppercase())
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct OtpState {
    pub len: usize,
    pub pattern: OtpPattern,
    slots: Vec<Option<char>>,
    pub active_slot: usize,
}

impl Default for OtpState {
    fn default() -> Self {
        Self::new(6, OtpPattern::DigitsOnly)
    }
}

impl OtpState {
    pub fn new(len: usize, pattern: OtpPattern) -> Self {
        let n = len.clamp(2, 12);
        Self {
            len: n,
            pattern,
            slots: vec![None; n],
            active_slot: 0,
        }
    }

    pub fn slots(&self) -> &[Option<char>] {
        &self.slots
    }

    pub fn value(&self) -> String {
        self.slots.iter().flatten().collect()
    }

    pub fn is_complete(&self) -> bool {
        self.slots.iter().all(Option::is_some)
    }

    /// Zero-echo programmatic setter; strips separators (`-`, spaces) and clamps to `len`.
    pub fn set_value(&mut self, raw: &str) {
        self.slots.fill(None);
        let mut idx = 0;
        for ch in raw.chars() {
            if idx >= self.len {
                break;
            }
            if let Some(clean) = self.pattern.filter_char(ch) {
                self.slots[idx] = Some(clean);
                idx += 1;
            }
        }
        self.active_slot = idx.min(self.len - 1);
    }

    /// Handles typing or multi-character clipboard paste (`"123-456"` -> fills 6 slots cleanly).
    /// Returns `(changed, just_completed)`.
    pub fn insert_text(&mut self, text: &str, is_composing: bool) -> (bool, bool) {
        if is_composing {
            return (false, false);
        }
        let filtered: Vec<char> = text
            .chars()
            .filter_map(|c| self.pattern.filter_char(c))
            .collect();
        if filtered.is_empty() {
            return (false, false);
        }
        let prev = self.slots.clone();
        // Multi-char paste fills from slot 0 when pasting full code, otherwise from active_slot:
        let mut pos = if filtered.len() >= self.len {
            0
        } else {
            self.active_slot.min(self.len - 1)
        };
        for ch in filtered {
            if pos >= self.len {
                break;
            }
            self.slots[pos] = Some(ch);
            pos += 1;
        }
        self.active_slot = pos.min(self.len - 1);
        let changed = self.slots != prev;
        (changed, changed && self.is_complete())
    }

    pub fn backspace(&mut self, is_composing: bool) -> bool {
        if is_composing {
            return false;
        }
        let pos = self.active_slot.min(self.len - 1);
        if self.slots[pos].is_some() {
            self.slots[pos] = None;
            return true;
        }
        if pos > 0 {
            self.active_slot = pos - 1;
            if self.slots[self.active_slot].is_some() {
                self.slots[self.active_slot] = None;
                return true;
            }
        }
        false
    }

    pub fn move_left(&mut self) {
        if self.active_slot > 0 {
            self.active_slot -= 1;
        }
    }

    pub fn move_right(&mut self) {
        let max_reach = self
            .slots
            .iter()
            .position(Option::is_none)
            .unwrap_or(self.len - 1)
            .min(self.len - 1);
        if self.active_slot < max_reach {
            self.active_slot += 1;
        }
    }

    pub fn set_active_slot(&mut self, idx: usize) {
        let first_empty = self
            .slots
            .iter()
            .position(Option::is_none)
            .unwrap_or(self.len - 1);
        self.active_slot = idx.min(first_empty).min(self.len - 1);
    }

    /// Applies an accessibility / DOM `<input>` `REPLACE_TEXT` diff (`[start..end)` -> `text`)
    /// with slot-overwrite typing, separator-stripping multi-digit paste, and range deletion.
    /// Returns `(changed, just_completed)`.
    pub fn replace_range(&mut self, start: usize, end: usize, text: &str) -> (bool, bool) {
        let prev = self.slots.clone();
        if text.is_empty() {
            if end > start {
                let mut chars: Vec<char> = self.slots.iter().flatten().copied().collect();
                let s0 = start.min(chars.len());
                let s1 = end.min(chars.len());
                if s1 > s0 {
                    chars.drain(s0..s1);
                    self.slots.fill(None);
                    for (i, ch) in chars.into_iter().take(self.len).enumerate() {
                        self.slots[i] = Some(ch);
                    }
                }
                self.set_active_slot(s0);
            }
            let changed = self.slots != prev;
            return (changed, false);
        }

        let filtered: Vec<char> = text
            .chars()
            .filter_map(|c| self.pattern.filter_char(c))
            .collect();
        if filtered.is_empty() {
            return (false, false);
        }
        if filtered.len() >= self.len {
            self.set_value(text);
            let changed = self.slots != prev;
            return (changed, changed && self.is_complete());
        }

        if end > start {
            let mut chars: Vec<char> = self.slots.iter().flatten().copied().collect();
            let s0 = start.min(chars.len());
            let s1 = end.min(chars.len());
            if s1 > s0 {
                chars.drain(s0..s1);
            }
            for (off, ch) in filtered.iter().copied().enumerate() {
                let pos = (s0 + off).min(chars.len());
                if pos < self.len {
                    chars.insert(pos, ch);
                }
            }
            chars.truncate(self.len);
            self.slots.fill(None);
            for (i, ch) in chars.into_iter().enumerate() {
                self.slots[i] = Some(ch);
            }
            self.set_active_slot(s0 + filtered.len());
        } else {
            self.set_active_slot(start);
            let _ = self.insert_text(text, false);
        }
        let changed = self.slots != prev;
        (changed, changed && self.is_complete())
    }
}

// ============================================================================
// 5. Carousel Bounded / Looping State Machine
// ============================================================================

#[derive(Clone, Debug)]
pub struct CarouselState {
    count: usize,
    index: usize,
    pub loop_slides: bool,
}

impl Default for CarouselState {
    fn default() -> Self {
        Self::new(4, false)
    }
}

impl CarouselState {
    pub fn new(count: usize, loop_slides: bool) -> Self {
        Self {
            count,
            index: 0,
            loop_slides,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn index(&self) -> usize {
        if self.count == 0 {
            0
        } else {
            self.index.min(self.count - 1)
        }
    }

    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        if count == 0 {
            self.index = 0;
        } else if self.index >= count {
            self.index = count - 1;
        }
    }

    pub fn set_index(&mut self, index: usize) {
        if self.count == 0 {
            self.index = 0;
        } else {
            self.index = index.min(self.count - 1);
        }
    }

    pub fn can_prev(&self) -> bool {
        self.count > 1 && (self.loop_slides || self.index() > 0)
    }

    pub fn can_next(&self) -> bool {
        self.count > 1 && (self.loop_slides || self.index() + 1 < self.count)
    }

    pub fn step_prev(&mut self) -> bool {
        if !self.can_prev() {
            return false;
        }
        if self.index == 0 {
            self.index = self.count - 1;
        } else {
            self.index -= 1;
        }
        true
    }

    pub fn step_next(&mut self) -> bool {
        if !self.can_next() {
            return false;
        }
        self.index = (self.index + 1) % self.count;
        true
    }
}

// ============================================================================
// 6. Chart Multi-Series Normalization & Hover Hit Engine
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartKind {
    #[default]
    Bar,
    Line,
    Area,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeriesSpec {
    pub id: String,
    pub label: String,
    pub values: Vec<f64>,
    pub visible: bool,
    pub color_slot: usize,
}

#[derive(Clone, Debug)]
pub struct ChartModel {
    pub kind: ChartKind,
    pub categories: Vec<String>,
    pub series: Vec<ChartSeriesSpec>,
}

impl Default for ChartModel {
    fn default() -> Self {
        Self {
            kind: ChartKind::Bar,
            categories: vec![
                "Jan".into(),
                "Feb".into(),
                "Mar".into(),
                "Apr".into(),
                "May".into(),
                "Jun".into(),
            ],
            series: vec![
                ChartSeriesSpec {
                    id: "desktop".into(),
                    label: "Desktop".into(),
                    values: vec![186.0, 305.0, 237.0, 173.0, 209.0, 264.0],
                    visible: true,
                    color_slot: 0,
                },
                ChartSeriesSpec {
                    id: "mobile".into(),
                    label: "Mobile".into(),
                    values: vec![80.0, 200.0, 120.0, 190.0, 130.0, 178.0],
                    visible: true,
                    color_slot: 1,
                },
            ],
        }
    }
}

impl ChartModel {
    pub fn y_domain(&self) -> (f64, f64) {
        let mut min_v = 0.0_f64;
        let mut max_v = 0.0_f64;
        let mut any = false;
        for s in &self.series {
            if !s.visible {
                continue;
            }
            for &v in &s.values {
                if v.is_finite() {
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                    any = true;
                }
            }
        }
        if !any || (max_v - min_v).abs() < 1e-9 {
            return (0.0, 100.0);
        }
        let nice_top = ((max_v * 1.12) / 50.0).ceil() * 50.0;
        (min_v.min(0.0), nice_top.max(10.0))
    }

    pub fn toggle_series(&mut self, id: &str) -> bool {
        let visible_count = self.series.iter().filter(|s| s.visible).count();
        let Some(target) = self.series.iter_mut().find(|s| s.id == id) else {
            return false;
        };
        // Always keep at least 1 series visible so chart axes stay meaningful:
        if target.visible && visible_count <= 1 {
            return false;
        }
        target.visible = !target.visible;
        true
    }

    pub fn hit_category(&self, norm_x: f64) -> Option<usize> {
        let n = self.categories.len();
        if n == 0 || !(0.0..=1.0).contains(&norm_x) {
            return None;
        }
        let idx = ((norm_x * n as f64).floor() as usize).min(n - 1);
        Some(idx)
    }

    pub fn summary_text(&self) -> String {
        let active: Vec<String> = self
            .series
            .iter()
            .filter(|s| s.visible)
            .map(|s| {
                let sum: f64 = s.values.iter().copied().filter(|v| v.is_finite()).sum();
                format!("{} total {:.0}", s.label, sum)
            })
            .collect();
        format!(
            "{:?} chart across {} periods ({})",
            self.kind,
            self.categories.len(),
            active.join(", ")
        )
    }
}

// ============================================================================
// 7. Attachment Metadata & Upload State
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentPhase {
    #[default]
    Ready,
    Uploading(u8),
    Failed,
}

pub fn format_byte_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if b < MB {
        format!("{:.1} KB", b / KB)
    } else if b < GB {
        format!("{:.2} MB", b / MB)
    } else {
        format!("{:.2} GB", b / GB)
    }
}

// ============================================================================
// 8. MessageScroller Streaming Stick-to-Bottom & Prepend Anchor
// ============================================================================

#[derive(Clone, Debug)]
pub struct MessageStreamState {
    pub following_bottom: bool,
    pub unread_below: usize,
    pub detach_threshold_px: f64,
}

impl Default for MessageStreamState {
    fn default() -> Self {
        Self {
            following_bottom: true,
            unread_below: 0,
            detach_threshold_px: 28.0,
        }
    }
}

impl MessageStreamState {
    /// Updates follow state after user scrolls to `scroll_y` given `max_scroll_y`.
    pub fn on_user_scroll(&mut self, scroll_y: f64, max_scroll_y: f64) {
        let dist_from_bottom = (max_scroll_y - scroll_y).max(0.0);
        if dist_from_bottom <= self.detach_threshold_px {
            self.following_bottom = true;
            self.unread_below = 0;
        } else {
            self.following_bottom = false;
        }
    }

    /// Called when a streamed chunk or new message arrives at the bottom.
    /// Returns `true` if the viewport should auto-scroll to the new `max_scroll_y`.
    pub fn on_new_message_appended(&mut self, count_increment: usize) -> bool {
        if self.following_bottom {
            self.unread_below = 0;
            true
        } else {
            self.unread_below = self.unread_below.saturating_add(count_increment);
            false
        }
    }

    /// Computes adjusted `scroll_y` after prepending older history above the current viewport so
    /// the reader's visible turn stays rock-steady with 0px visual jump.
    pub fn compensated_scroll_after_prepend(
        old_scroll_y: f64,
        old_content_h: f64,
        new_content_h: f64,
    ) -> f64 {
        let delta = (new_content_h - old_content_h).max(0.0);
        (old_scroll_y + delta).max(0.0)
    }

    pub fn jump_to_bottom(&mut self) {
        self.following_bottom = true;
        self.unread_below = 0;
    }
}

// ============================================================================
// 9. Trace Execution Tree Rollup
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceStatus {
    #[default]
    Completed,
    Running,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceStepSpec {
    pub id: String,
    pub kind_badge: String,
    pub title: String,
    pub detail: String,
    pub duration_ms: u32,
    pub status: TraceStatus,
}

#[derive(Clone, Debug, Default)]
pub struct TraceTreeState {
    steps: Vec<TraceStepSpec>,
    expanded_ids: BTreeSet<String>,
}

impl TraceTreeState {
    pub fn new(steps: Vec<TraceStepSpec>) -> Self {
        let mut expanded_ids = BTreeSet::new();
        if let Some(first) = steps.first() {
            expanded_ids.insert(first.id.clone());
        }
        Self {
            steps,
            expanded_ids,
        }
    }

    pub fn steps(&self) -> &[TraceStepSpec] {
        &self.steps
    }

    pub fn is_expanded(&self, id: &str) -> bool {
        self.expanded_ids.contains(id)
    }

    pub fn toggle(&mut self, id: &str) -> bool {
        if !self.steps.iter().any(|s| s.id == id) {
            return false;
        }
        if !self.expanded_ids.remove(id) {
            self.expanded_ids.insert(id.to_owned());
        }
        true
    }

    pub fn total_duration_ms(&self) -> u32 {
        self.steps
            .iter()
            .fold(0u32, |acc, s| acc.saturating_add(s.duration_ms))
    }
}

// ============================================================================
// 10. Questionnaire Multi-Step Flow
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestionnaireKind {
    SingleChoice(Vec<String>),
    MultiChoice(Vec<String>),
    Freeform { placeholder: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireStepSpec {
    pub id: String,
    pub prompt: String,
    pub description: String,
    pub kind: QuestionnaireKind,
    pub skippable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireAnswer {
    pub selected: BTreeSet<usize>,
    pub freeform: String,
    pub skipped: bool,
}

#[derive(Clone, Debug)]
pub struct QuestionnaireState {
    steps: Vec<QuestionnaireStepSpec>,
    answers: Vec<QuestionnaireAnswer>,
    current: usize,
    completed: bool,
}

impl QuestionnaireState {
    pub fn new(steps: Vec<QuestionnaireStepSpec>) -> Self {
        let n = steps.len();
        Self {
            steps,
            answers: vec![QuestionnaireAnswer::default(); n],
            current: 0,
            completed: false,
        }
    }

    pub fn steps(&self) -> &[QuestionnaireStepSpec] {
        &self.steps
    }

    pub fn current_index(&self) -> usize {
        self.current
    }

    pub fn is_completed(&self) -> bool {
        self.completed
    }

    pub fn current_step(&self) -> Option<&QuestionnaireStepSpec> {
        self.steps.get(self.current)
    }

    pub fn current_answer(&self) -> Option<&QuestionnaireAnswer> {
        self.answers.get(self.current)
    }

    pub fn select_option(&mut self, idx: usize) -> bool {
        let Some(step) = self.steps.get(self.current) else {
            return false;
        };
        let ans = &mut self.answers[self.current];
        match &step.kind {
            QuestionnaireKind::SingleChoice(opts) if idx < opts.len() => {
                ans.selected.clear();
                ans.selected.insert(idx);
                ans.skipped = false;
                true
            }
            QuestionnaireKind::MultiChoice(opts) if idx < opts.len() => {
                if !ans.selected.remove(&idx) {
                    ans.selected.insert(idx);
                }
                ans.skipped = false;
                true
            }
            _ => false,
        }
    }

    pub fn set_freeform(&mut self, text: impl Into<String>) {
        if let Some(ans) = self.answers.get_mut(self.current) {
            ans.freeform = text.into();
            if !ans.freeform.trim().is_empty() {
                ans.skipped = false;
            }
        }
    }

    pub fn can_advance(&self) -> bool {
        let Some(step) = self.current_step() else {
            return false;
        };
        let Some(ans) = self.current_answer() else {
            return false;
        };
        match &step.kind {
            QuestionnaireKind::SingleChoice(_) | QuestionnaireKind::MultiChoice(_) => {
                !ans.selected.is_empty()
            }
            QuestionnaireKind::Freeform { .. } => !ans.freeform.trim().is_empty(),
        }
    }

    pub fn advance(&mut self) -> Result<bool, &'static str> {
        if self.completed || self.steps.is_empty() {
            return Ok(true);
        }
        if !self.can_advance() {
            return Err("Select or enter an answer, or click Skip if optional.");
        }
        if self.current + 1 >= self.steps.len() {
            self.completed = true;
            Ok(true)
        } else {
            self.current += 1;
            Ok(false)
        }
    }

    pub fn skip(&mut self) -> bool {
        let Some(step) = self.steps.get(self.current) else {
            return false;
        };
        if !step.skippable || self.completed {
            return false;
        }
        self.answers[self.current].skipped = true;
        if self.current + 1 >= self.steps.len() {
            self.completed = true;
        } else {
            self.current += 1;
        }
        true
    }

    pub fn back(&mut self) -> bool {
        if self.completed {
            self.completed = false;
            return true;
        }
        if self.current > 0 {
            self.current -= 1;
            true
        } else {
            false
        }
    }

    pub fn reset(&mut self) {
        for a in &mut self.answers {
            *a = QuestionnaireAnswer::default();
        }
        self.current = 0;
        self.completed = false;
    }

    pub fn summary(&self) -> String {
        let answered = self
            .answers
            .iter()
            .filter(|a| !a.skipped && (!a.selected.is_empty() || !a.freeform.trim().is_empty()))
            .count();
        let skipped = self.answers.iter().filter(|a| a.skipped).count();
        format!(
            "{answered}/{} answered · {skipped} skipped",
            self.steps.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_initials_handles_cjk_latin_hyphenated_and_empty_safely() {
        assert_eq!(avatar_initials(""), "?");
        assert_eq!(avatar_initials("   "), "?");
        assert_eq!(avatar_initials("Ada Lovelace"), "AL");
        assert_eq!(avatar_initials("shadcn"), "SH");
        assert_eq!(avatar_initials("Jean-Luc Picard"), "JP");
        assert_eq!(avatar_initials("李白"), "李");
        assert_eq!(avatar_initials("  王 小明 "), "王");
    }

    #[test]
    fn accordion_enforces_single_collapsible_multiple_and_disabled_skip_roving() {
        let items = vec![
            AccordionItemSpec {
                id: "a".into(),
                title: "A".into(),
                body: "1".into(),
                enabled: true,
            },
            AccordionItemSpec {
                id: "b".into(),
                title: "B".into(),
                body: "2".into(),
                enabled: false,
            },
            AccordionItemSpec {
                id: "c".into(),
                title: "C".into(),
                body: "3".into(),
                enabled: true,
            },
        ];
        let mut acc = AccordionState::new(AccordionMode::Single, true, items.clone());
        assert!(acc.toggle_user("a"));
        assert_eq!(acc.open_ids(), vec!["a"]);
        assert!(!acc.toggle_user("b"), "disabled item must reject toggle");
        assert!(acc.toggle_user("c"));
        assert_eq!(acc.open_ids(), vec!["c"], "Single mode closes previous");
        assert!(acc.toggle_user("c"));
        assert!(acc.open_ids().is_empty(), "collapsible Single mode closes");

        // Roving focus skips disabled index 1:
        acc.focus_edge(true);
        assert_eq!(acc.focused_index(), Some(0));
        assert_eq!(acc.move_focus(1), Some(2));
        assert_eq!(acc.move_focus(1), Some(0));

        let mut multi = AccordionState::new(AccordionMode::Multiple, false, items);
        multi.set_open_ids(["a", "c"]);
        assert_eq!(multi.open_ids(), vec!["a", "c"]);
    }

    #[test]
    fn toggle_group_and_otp_enforce_paste_stripping_ime_guard_and_roving_focus() {
        let items = vec![
            ToggleGroupItemSpec {
                id: "left".into(),
                label: "L".into(),
                enabled: true,
            },
            ToggleGroupItemSpec {
                id: "mid".into(),
                label: "M".into(),
                enabled: false,
            },
            ToggleGroupItemSpec {
                id: "right".into(),
                label: "R".into(),
                enabled: true,
            },
        ];
        let mut tg = ToggleGroupState::new(ToggleGroupMode::Single, false, items);
        tg.set_selected_ids(["left"]);
        assert!(
            !tg.toggle_user("left"),
            "disallowed empty single keeps selection"
        );
        assert!(!tg.toggle_user("mid"), "disabled toggle rejected");
        assert_eq!(tg.step_roving(1), Some(2));
        assert!(tg.toggle_user("right"));
        assert_eq!(tg.selected_ids(), vec!["right"]);

        let mut otp = OtpState::new(6, OtpPattern::DigitsOnly);
        assert_eq!(
            otp.insert_text("12", true),
            (false, false),
            "IME preedit blocked"
        );
        assert_eq!(otp.insert_text("123-456", false), (true, true));
        assert_eq!(otp.value(), "123456");
        assert!(otp.backspace(false));
        assert_eq!(otp.value(), "12345");
        assert!(!otp.is_complete());

        // Accessibility / DOM `<input>` `replace_range` overwrite, range delete, and separator paste:
        otp.set_value("482");
        assert_eq!(otp.active_slot, 3);
        assert_eq!(otp.replace_range(1, 1, "9"), (true, false));
        assert_eq!(otp.value(), "492");
        assert_eq!(otp.active_slot, 2);
        assert_eq!(otp.replace_range(2, 3, ""), (true, false));
        assert_eq!(otp.value(), "49");
        assert_eq!(otp.active_slot, 2);
        assert_eq!(otp.replace_range(0, 2, "918-204"), (true, true));
        assert_eq!(otp.value(), "918204");
        assert!(otp.is_complete());
    }

    #[test]
    fn carousel_chart_message_scroller_trace_and_questionnaire_contracts_hold() {
        let mut car = CarouselState::new(3, false);
        assert!(!car.can_prev());
        assert!(car.step_next());
        assert_eq!(car.index(), 1);
        car.set_count(1);
        assert_eq!(car.index(), 0);

        let mut chart = ChartModel::default();
        assert_eq!(chart.hit_category(0.0), Some(0));
        assert_eq!(chart.hit_category(0.99), Some(5));
        assert!(chart.toggle_series("mobile"));
        assert!(
            !chart.toggle_series("desktop"),
            "last visible chart series cannot be hidden"
        );

        let mut stream = MessageStreamState::default();
        stream.on_user_scroll(200.0, 600.0);
        assert!(!stream.following_bottom);
        assert!(!stream.on_new_message_appended(2));
        assert_eq!(stream.unread_below, 2);
        assert_eq!(
            MessageStreamState::compensated_scroll_after_prepend(200.0, 1000.0, 1320.0),
            520.0
        );
        stream.jump_to_bottom();
        assert!(stream.following_bottom && stream.unread_below == 0);

        let mut q = QuestionnaireState::new(vec![
            QuestionnaireStepSpec {
                id: "role".into(),
                prompt: "Role?".into(),
                description: "".into(),
                kind: QuestionnaireKind::SingleChoice(vec!["Rust".into(), "UI".into()]),
                skippable: false,
            },
            QuestionnaireStepSpec {
                id: "note".into(),
                prompt: "Notes".into(),
                description: "".into(),
                kind: QuestionnaireKind::Freeform {
                    placeholder: "Optional".into(),
                },
                skippable: true,
            },
        ]);
        assert!(q.advance().is_err());
        assert!(q.select_option(0));
        assert_eq!(q.advance(), Ok(false));
        assert!(q.skip());
        assert!(q.is_completed());
        assert!(q.back());
        assert!(!q.is_completed());
    }
}
