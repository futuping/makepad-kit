//! Pure state machines for v0.4 `C3` workspace editing & property inspection controls:
//! - `K-045 KitInlineRename` (`workbench`: IME-safe Enter, server rejection preserving draft + error,
//!   deleted-target cleanup without writing to new nodes, configurable blur policy, `Esc` restore)
//! - `K-046 KitPropertyGrid` (`inspector`: stable property descriptors, `Mixed` multi-target values,
//!   open+close zero-write invariant, single-intent batch edits, partial read-only target policies)
//! - `K-047 KitInspectorPanel` (`inspector`: collapsible groups, empty selection, dirty-draft target
//!   switch guard `Save` / `Discard` / `Keep editing`, `(entity_id, revision)` async token isolation)
//!
//! Zero GUI, I/O, or clock dependencies (`#![forbid(unsafe_code)]`).

use crate::SelectOption;
use std::collections::{BTreeMap, BTreeSet};

// =============================================================================
// K-045 InlineRename Pure State Machine
// =============================================================================

/// Configurable behavior when an active `KitInlineRename` editor loses focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InlineRenameBlurPolicy {
    /// Commits a modified, valid draft when focus leaves the editor (default desktop tree/tab UX).
    #[default]
    CommitOnBlur,
    /// Discards the draft and restores `original_name` when focus leaves without pressing `Enter`.
    CancelOnBlur,
}

/// Ticket emitted when `KitInlineRename` requests the host to commit a rename.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineRenameTicket {
    pub seq: u64,
    pub target_id: String,
    pub expected_revision: u64,
    pub original_name: String,
    pub proposed_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InlineRenameOutcome {
    /// IME composition consumed the key (`Return`/`Escape`); stay in edit mode with zero commit.
    HandledByIme,
    /// Draft matched `original_name`; exited edit mode cleanly with zero host write requests.
    UnchangedNoOp,
    /// Local validation failed (e.g. empty trimmed name); stay in edit mode and show inline error.
    ValidationFailed(String),
    /// Emitted one host rename commit request ticket.
    CommitRequested(InlineRenameTicket),
    /// Cancelled edit mode, restored `original_name`, and requested focus return.
    Cancelled {
        target_id: String,
        restored_name: String,
    },
    /// Not currently in edit mode (or already awaiting host response).
    Ignored,
}

#[derive(Clone, Debug)]
struct ActiveRenameSession {
    original_name: String,
    draft: String,
    expected_revision: u64,
    error: Option<String>,
    pending_ticket: Option<u64>,
    composing: bool,
}

#[derive(Clone, Debug)]
pub struct InlineRenameState {
    target_id: String,
    committed_name: String,
    revision: u64,
    blur_policy: InlineRenameBlurPolicy,
    require_non_empty: bool,
    session: Option<ActiveRenameSession>,
    next_ticket_seq: u64,
}

impl Default for InlineRenameState {
    fn default() -> Self {
        Self {
            target_id: String::new(),
            committed_name: String::new(),
            revision: 1,
            blur_policy: InlineRenameBlurPolicy::CommitOnBlur,
            require_non_empty: true,
            session: None,
            next_ticket_seq: 1,
        }
    }
}

impl InlineRenameState {
    pub fn new(
        target_id: impl Into<String>,
        committed_name: impl Into<String>,
        revision: u64,
    ) -> Self {
        Self {
            target_id: target_id.into(),
            committed_name: committed_name.into(),
            revision,
            ..Self::default()
        }
    }

    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    pub fn committed_name(&self) -> &str {
        &self.committed_name
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn blur_policy(&self) -> InlineRenameBlurPolicy {
        self.blur_policy
    }

    pub fn set_blur_policy(&mut self, policy: InlineRenameBlurPolicy) {
        self.blur_policy = policy;
    }

    pub fn require_non_empty(&self) -> bool {
        self.require_non_empty
    }

    pub fn set_require_non_empty(&mut self, require: bool) {
        self.require_non_empty = require;
    }

    pub fn is_editing(&self) -> bool {
        self.session.is_some()
    }

    pub fn is_awaiting_host(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| s.pending_ticket.is_some())
    }

    pub fn is_composing(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.composing)
    }

    pub fn draft(&self) -> Option<&str> {
        self.session.as_ref().map(|s| s.draft.as_str())
    }

    pub fn error(&self) -> Option<&str> {
        self.session.as_ref().and_then(|s| s.error.as_deref())
    }

    pub fn display_text(&self) -> &str {
        self.session
            .as_ref()
            .map_or(self.committed_name.as_str(), |s| s.draft.as_str())
    }

    /// Rebinds to a target snapshot (`Echoes: 0`). Any in-flight ticket from a previous target
    /// is automatically invalidated because `(target_id, pending_ticket)` no longer matches.
    pub fn bind_target(
        &mut self,
        target_id: impl Into<String>,
        committed_name: impl Into<String>,
        revision: u64,
    ) {
        self.target_id = target_id.into();
        self.committed_name = committed_name.into();
        self.revision = revision;
        self.session = None;
    }

    /// Cleans up active editing if `deleted_target_id` matches the active target, preventing any
    /// late callback from writing into a subsequently mounted/selected node.
    pub fn notify_target_deleted(&mut self, deleted_target_id: &str) -> bool {
        if !self.target_id.is_empty() && self.target_id == deleted_target_id {
            self.session = None;
            self.target_id.clear();
            self.committed_name.clear();
            return true;
        }
        false
    }

    pub fn begin_edit(&mut self) -> bool {
        if self.target_id.is_empty() {
            return false;
        }
        if self.session.is_some() {
            return true;
        }
        self.session = Some(ActiveRenameSession {
            original_name: self.committed_name.clone(),
            draft: self.committed_name.clone(),
            expected_revision: self.revision,
            error: None,
            pending_ticket: None,
            composing: false,
        });
        true
    }

    pub fn update_draft(&mut self, next_draft: impl Into<String>) {
        if let Some(s) = &mut self.session {
            s.draft = next_draft.into();
            if s.error.is_some() {
                s.error = None;
            }
        }
    }

    pub fn set_composing(&mut self, composing: bool) {
        if let Some(s) = &mut self.session {
            s.composing = composing;
        }
    }

    pub fn on_enter(&mut self) -> InlineRenameOutcome {
        let Some(s) = &mut self.session else {
            return InlineRenameOutcome::Ignored;
        };
        if s.composing {
            return InlineRenameOutcome::HandledByIme;
        }
        if s.pending_ticket.is_some() {
            return InlineRenameOutcome::Ignored;
        }
        let proposed = s.draft.trim().to_owned();
        if self.require_non_empty && proposed.is_empty() {
            let msg = "Name cannot be empty.".to_owned();
            s.error = Some(msg.clone());
            return InlineRenameOutcome::ValidationFailed(msg);
        }
        if proposed == s.original_name {
            self.session = None;
            return InlineRenameOutcome::UnchangedNoOp;
        }
        let seq = self.next_ticket_seq;
        self.next_ticket_seq += 1;
        s.pending_ticket = Some(seq);
        s.error = None;
        let ticket = InlineRenameTicket {
            seq,
            target_id: self.target_id.clone(),
            expected_revision: s.expected_revision,
            original_name: s.original_name.clone(),
            proposed_name: proposed,
        };
        InlineRenameOutcome::CommitRequested(ticket)
    }

    pub fn on_escape(&mut self) -> InlineRenameOutcome {
        let Some(s) = &mut self.session else {
            return InlineRenameOutcome::Ignored;
        };
        if s.composing {
            s.composing = false;
            return InlineRenameOutcome::HandledByIme;
        }
        let restored = s.original_name.clone();
        self.committed_name = restored.clone();
        self.session = None;
        InlineRenameOutcome::Cancelled {
            target_id: self.target_id.clone(),
            restored_name: restored,
        }
    }

    pub fn on_blur(&mut self) -> InlineRenameOutcome {
        if self.session.is_none() {
            return InlineRenameOutcome::Ignored;
        }
        match self.blur_policy {
            InlineRenameBlurPolicy::CommitOnBlur => {
                if self.is_composing() {
                    self.set_composing(false);
                }
                self.on_enter()
            }
            InlineRenameBlurPolicy::CancelOnBlur => {
                self.set_composing(false);
                self.on_escape()
            }
        }
    }

    /// Host accepts a rename ticket. Returns `false` and discards stale callbacks if the target
    /// changed, was deleted, or `ticket` does not match the active pending session.
    pub fn accept_commit(
        &mut self,
        ticket: &InlineRenameTicket,
        accepted_name: impl Into<String>,
        new_revision: u64,
    ) -> bool {
        if self.target_id.is_empty() || self.target_id != ticket.target_id {
            return false;
        }
        let matches = self
            .session
            .as_ref()
            .is_some_and(|s| s.pending_ticket == Some(ticket.seq));
        if !matches {
            return false;
        }
        self.committed_name = accepted_name.into();
        self.revision = new_revision;
        self.session = None;
        true
    }

    /// Host rejects a rename ticket: stays in edit mode, preserves 100% of user `draft`,
    /// clears in-flight lock, and surfaces `error_message` inline.
    pub fn reject_commit(
        &mut self,
        ticket: &InlineRenameTicket,
        error_message: impl Into<String>,
    ) -> bool {
        if self.target_id.is_empty() || self.target_id != ticket.target_id {
            return false;
        }
        let Some(s) = &mut self.session else {
            return false;
        };
        if s.pending_ticket != Some(ticket.seq) {
            return false;
        }
        s.pending_ticket = None;
        s.error = Some(error_message.into());
        true
    }
}

// =============================================================================
// K-046 PropertyGrid Pure State Machine
// =============================================================================

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    Text(String),
    Number(f64),
    Bool(bool),
    Enum(String),
}

impl PropertyValue {
    pub fn format_summary(&self) -> String {
        match self {
            Self::Text(s) => s.clone(),
            Self::Number(n) => {
                if (*n - n.round()).abs() < 1e-9 {
                    format!("{}", n.round() as i64)
                } else {
                    format!("{n:.2}")
                }
            }
            Self::Bool(b) => if *b { "true" } else { "false" }.to_owned(),
            Self::Enum(id) => id.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyKind {
    Text {
        placeholder: String,
    },
    Number {
        min: Option<f64>,
        max: Option<f64>,
        step: f64,
    },
    Bool,
    Enum {
        options: Vec<SelectOption>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyDescriptor {
    pub key: String,
    pub label: String,
    pub group: String,
    pub kind: PropertyKind,
    pub read_only: bool,
    pub description: String,
}

impl PropertyDescriptor {
    pub fn text(
        key: impl Into<String>,
        label: impl Into<String>,
        group: impl Into<String>,
        placeholder: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            group: group.into(),
            kind: PropertyKind::Text {
                placeholder: placeholder.into(),
            },
            read_only: false,
            description: String::new(),
        }
    }

    pub fn number(
        key: impl Into<String>,
        label: impl Into<String>,
        group: impl Into<String>,
        min: Option<f64>,
        max: Option<f64>,
        step: f64,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            group: group.into(),
            kind: PropertyKind::Number { min, max, step },
            read_only: false,
            description: String::new(),
        }
    }

    pub fn boolean(
        key: impl Into<String>,
        label: impl Into<String>,
        group: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            group: group.into(),
            kind: PropertyKind::Bool,
            read_only: false,
            description: String::new(),
        }
    }

    pub fn enumeration(
        key: impl Into<String>,
        label: impl Into<String>,
        group: impl Into<String>,
        options: Vec<SelectOption>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            group: group.into(),
            kind: PropertyKind::Enum { options },
            read_only: false,
            description: String::new(),
        }
    }

    pub fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyTargetSnapshot {
    pub target_id: String,
    pub title: String,
    pub revision: u64,
    pub values: BTreeMap<String, PropertyValue>,
    pub read_only_keys: BTreeSet<String>,
}

impl PropertyTargetSnapshot {
    pub fn new(target_id: impl Into<String>, title: impl Into<String>, revision: u64) -> Self {
        Self {
            target_id: target_id.into(),
            title: title.into(),
            revision,
            values: BTreeMap::new(),
            read_only_keys: BTreeSet::new(),
        }
    }

    pub fn with_value(mut self, key: impl Into<String>, value: PropertyValue) -> Self {
        self.values.insert(key.into(), value);
        self
    }

    pub fn with_read_only_key(mut self, key: impl Into<String>) -> Self {
        self.read_only_keys.insert(key.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResolvedPropertyValue {
    Missing,
    Uniform(PropertyValue),
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PartialReadOnlyPolicy {
    /// Rejects batch edit if any selected target marks the property read-only.
    #[default]
    RejectAll,
    /// Applies batch edit only to writable targets and explicitly reports skipped read-only IDs.
    ApplyWritableOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyTargetStamp {
    pub target_id: String,
    pub expected_revision: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyBatchPatch {
    pub key: String,
    pub value: PropertyValue,
    pub writable_targets: Vec<PropertyTargetStamp>,
    pub skipped_read_only_targets: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyCommitReject {
    NoTargets,
    UnknownProperty(String),
    DescriptorReadOnly(String),
    AllTargetsReadOnly(Vec<String>),
    PartialTargetsReadOnly {
        writable: Vec<String>,
        read_only: Vec<String>,
    },
    TypeMismatch(String),
    OutOfBounds {
        min: Option<f64>,
        max: Option<f64>,
        found: f64,
    },
    InvalidOption(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedPropertyRow {
    pub descriptor: PropertyDescriptor,
    pub value: ResolvedPropertyValue,
    pub writable_target_ids: Vec<String>,
    pub read_only_target_ids: Vec<String>,
    pub effectively_read_only: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PropertyGridState {
    descriptors: Vec<PropertyDescriptor>,
    targets: Vec<PropertyTargetSnapshot>,
    partial_read_only_policy: PartialReadOnlyPolicy,
}

impl PropertyGridState {
    pub fn descriptors(&self) -> &[PropertyDescriptor] {
        &self.descriptors
    }

    pub fn set_descriptors(&mut self, descriptors: Vec<PropertyDescriptor>) {
        self.descriptors = descriptors;
    }

    pub fn targets(&self) -> &[PropertyTargetSnapshot] {
        &self.targets
    }

    pub fn set_targets(&mut self, targets: Vec<PropertyTargetSnapshot>) {
        self.targets = targets;
    }

    pub fn partial_read_only_policy(&self) -> PartialReadOnlyPolicy {
        self.partial_read_only_policy
    }

    pub fn set_partial_read_only_policy(&mut self, policy: PartialReadOnlyPolicy) {
        self.partial_read_only_policy = policy;
    }

    pub fn groups(&self) -> Vec<String> {
        let mut out = Vec::new();
        for d in &self.descriptors {
            if !out.contains(&d.group) {
                out.push(d.group.clone());
            }
        }
        out
    }

    pub fn resolve_rows(&self) -> Vec<ResolvedPropertyRow> {
        self.descriptors
            .iter()
            .map(|desc| self.resolve_row_for(desc))
            .collect()
    }

    pub fn resolve_value(&self, key: &str) -> ResolvedPropertyValue {
        let Some(desc) = self.descriptors.iter().find(|d| d.key == key) else {
            return ResolvedPropertyValue::Missing;
        };
        self.resolve_row_for(desc).value
    }

    fn resolve_row_for(&self, desc: &PropertyDescriptor) -> ResolvedPropertyRow {
        if self.targets.is_empty() {
            return ResolvedPropertyRow {
                descriptor: desc.clone(),
                value: ResolvedPropertyValue::Missing,
                writable_target_ids: Vec::new(),
                read_only_target_ids: Vec::new(),
                effectively_read_only: true,
            };
        }
        let mut resolved = ResolvedPropertyValue::Missing;
        let mut writable = Vec::new();
        let mut read_only = Vec::new();

        for target in &self.targets {
            if desc.read_only || target.read_only_keys.contains(&desc.key) {
                read_only.push(target.target_id.clone());
            } else {
                writable.push(target.target_id.clone());
            }

            if let Some(val) = target.values.get(&desc.key) {
                resolved = match resolved {
                    ResolvedPropertyValue::Missing => ResolvedPropertyValue::Uniform(val.clone()),
                    ResolvedPropertyValue::Uniform(ref prev) => {
                        if prev == val {
                            ResolvedPropertyValue::Uniform(val.clone())
                        } else {
                            ResolvedPropertyValue::Mixed
                        }
                    }
                    ResolvedPropertyValue::Mixed => ResolvedPropertyValue::Mixed,
                };
            } else if !matches!(resolved, ResolvedPropertyValue::Missing) {
                resolved = ResolvedPropertyValue::Mixed;
            }
        }

        let effectively_read_only = desc.read_only
            || writable.is_empty()
            || (self.partial_read_only_policy == PartialReadOnlyPolicy::RejectAll
                && !read_only.is_empty());

        ResolvedPropertyRow {
            descriptor: desc.clone(),
            value: resolved,
            writable_target_ids: writable,
            read_only_target_ids: read_only,
            effectively_read_only,
        }
    }

    /// Validates and builds a single atomic `PropertyBatchPatch` for `key` ONLY when the user
    /// explicitly commits a new value (`Mixed` opened & closed without edits never calls this,
    /// and if `Uniform(v)` equals `new_value` returns `Ok(None)` so 0 redundant intents fire!).
    pub fn build_batch_edit(
        &self,
        key: &str,
        new_value: PropertyValue,
    ) -> Result<Option<PropertyBatchPatch>, PropertyCommitReject> {
        if self.targets.is_empty() {
            return Err(PropertyCommitReject::NoTargets);
        }
        let desc = self
            .descriptors
            .iter()
            .find(|d| d.key == key)
            .ok_or_else(|| PropertyCommitReject::UnknownProperty(key.to_owned()))?;
        if desc.read_only {
            return Err(PropertyCommitReject::DescriptorReadOnly(key.to_owned()));
        }

        // Validate value type & domain constraints against `desc.kind`:
        match (&desc.kind, &new_value) {
            (PropertyKind::Text { .. }, PropertyValue::Text(_)) => {}
            (PropertyKind::Number { min, max, .. }, PropertyValue::Number(v)) => {
                if !v.is_finite()
                    || min.is_some_and(|lo| *v < lo - 1e-9)
                    || max.is_some_and(|hi| *v > hi + 1e-9)
                {
                    return Err(PropertyCommitReject::OutOfBounds {
                        min: *min,
                        max: *max,
                        found: *v,
                    });
                }
            }
            (PropertyKind::Bool, PropertyValue::Bool(_)) => {}
            (PropertyKind::Enum { options }, PropertyValue::Enum(id)) => {
                let valid = options.iter().any(|o| o.id == *id && o.enabled);
                if !valid {
                    return Err(PropertyCommitReject::InvalidOption(id.clone()));
                }
            }
            _ => return Err(PropertyCommitReject::TypeMismatch(key.to_owned())),
        }

        let row = self.resolve_row_for(desc);
        if row.writable_target_ids.is_empty() {
            return Err(PropertyCommitReject::AllTargetsReadOnly(
                row.read_only_target_ids,
            ));
        }
        if !row.read_only_target_ids.is_empty()
            && self.partial_read_only_policy == PartialReadOnlyPolicy::RejectAll
        {
            return Err(PropertyCommitReject::PartialTargetsReadOnly {
                writable: row.writable_target_ids,
                read_only: row.read_only_target_ids,
            });
        }

        // If all targets already uniformly hold `new_value`, emit 0 no-op patches:
        if row.read_only_target_ids.is_empty()
            && row.value == ResolvedPropertyValue::Uniform(new_value.clone())
        {
            return Ok(None);
        }

        let writable_stamps: Vec<PropertyTargetStamp> = self
            .targets
            .iter()
            .filter(|t| row.writable_target_ids.contains(&t.target_id))
            .map(|t| PropertyTargetStamp {
                target_id: t.target_id.clone(),
                expected_revision: t.revision,
            })
            .collect();

        Ok(Some(PropertyBatchPatch {
            key: key.to_owned(),
            value: new_value,
            writable_targets: writable_stamps,
            skipped_read_only_targets: row.read_only_target_ids,
        }))
    }
}

/// Helper for host applications to apply a validated `PropertyBatchPatch` to a target slice.
pub fn apply_property_patch_to_targets(
    targets: &mut [PropertyTargetSnapshot],
    patch: &PropertyBatchPatch,
) -> usize {
    let mut updated = 0usize;
    for stamp in &patch.writable_targets {
        if let Some(target) = targets
            .iter_mut()
            .find(|t| t.target_id == stamp.target_id && t.revision == stamp.expected_revision)
        {
            target.values.insert(patch.key.clone(), patch.value.clone());
            target.revision += 1;
            updated += 1;
        }
    }
    updated
}

// =============================================================================
// K-047 InspectorPanel Pure State Machine
// =============================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct InspectorValidationTicket {
    pub ticket_seq: u64,
    pub entity_stamps: Vec<PropertyTargetStamp>,
    pub patches: Vec<PropertyBatchPatch>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorSwitchChoice {
    SaveAndSwitch,
    DiscardAndSwitch,
    KeepEditing,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InspectorAsyncOutcome {
    /// Ticket matched current bound targets & revisions; patches applied and any queued target switch completed.
    Applied { switched_to_pending: bool },
    /// Ticket matched current targets, validation failed: draft & inline error preserved on current targets.
    FailedOnCurrent { error: String },
    /// Late response for a previous entity or stale revision was discarded without polluting current targets!
    DiscardedStale,
}

#[derive(Clone, Debug, Default)]
pub struct InspectorPanelState {
    grid: PropertyGridState,
    collapsed_groups: BTreeSet<String>,
    dirty_patches: BTreeMap<String, PropertyBatchPatch>,
    pending_switch: Option<Vec<PropertyTargetSnapshot>>,
    in_flight: Option<InspectorValidationTicket>,
    switch_after_in_flight: Option<Vec<PropertyTargetSnapshot>>,
    banner_error: Option<String>,
    next_ticket_seq: u64,
}

impl InspectorPanelState {
    pub fn grid(&self) -> &PropertyGridState {
        &self.grid
    }

    pub fn grid_mut(&mut self) -> &mut PropertyGridState {
        &mut self.grid
    }

    pub fn set_descriptors(&mut self, descriptors: Vec<PropertyDescriptor>) {
        self.grid.set_descriptors(descriptors);
    }

    pub fn is_empty_selection(&self) -> bool {
        self.grid.targets().is_empty()
    }

    pub fn is_group_collapsed(&self, group: &str) -> bool {
        self.collapsed_groups.contains(group)
    }

    pub fn toggle_group_collapsed(&mut self, group: &str) -> bool {
        if !self.collapsed_groups.remove(group) {
            self.collapsed_groups.insert(group.to_owned());
            true
        } else {
            false
        }
    }

    pub fn has_dirty_draft(&self) -> bool {
        !self.dirty_patches.is_empty() || self.in_flight.is_some()
    }

    pub fn dirty_patches(&self) -> &BTreeMap<String, PropertyBatchPatch> {
        &self.dirty_patches
    }

    pub fn has_pending_target_switch(&self) -> bool {
        self.pending_switch.is_some()
    }

    pub fn pending_switch_titles(&self) -> Vec<String> {
        self.pending_switch
            .as_ref()
            .map(|ts| ts.iter().map(|t| t.title.clone()).collect())
            .unwrap_or_default()
    }

    pub fn in_flight_ticket(&self) -> Option<&InspectorValidationTicket> {
        self.in_flight.as_ref()
    }

    pub fn banner_error(&self) -> Option<&str> {
        self.banner_error.as_deref()
    }

    /// Effective value shown in the inspector UI (staged dirty edit overrides committed snapshot).
    pub fn effective_value(&self, key: &str) -> ResolvedPropertyValue {
        if let Some(patch) = self.dirty_patches.get(key) {
            ResolvedPropertyValue::Uniform(patch.value.clone())
        } else {
            self.grid.resolve_value(key)
        }
    }

    /// Stages a user property edit into the inspector draft (`has_dirty_draft() == true`).
    pub fn stage_edit(
        &mut self,
        key: &str,
        new_value: PropertyValue,
    ) -> Result<bool, PropertyCommitReject> {
        match self.grid.build_batch_edit(key, new_value)? {
            Some(patch) => {
                self.dirty_patches.insert(key.to_owned(), patch);
                self.banner_error = None;
                Ok(true)
            }
            None => {
                self.dirty_patches.remove(key);
                Ok(false)
            }
        }
    }

    /// Immediately replaces bound targets (discarding drafts — used for initial load or confirmed reset).
    pub fn force_set_targets(&mut self, targets: Vec<PropertyTargetSnapshot>) {
        self.grid.set_targets(targets);
        self.dirty_patches.clear();
        self.pending_switch = None;
        self.in_flight = None;
        self.switch_after_in_flight = None;
        self.banner_error = None;
    }

    /// Requests switching inspected targets to `next_targets`.
    /// If current targets have unsaved dirty edits or an in-flight async save, holds a pending
    /// confirmation prompt (`Save` / `Discard` / `Keep editing`) and returns `false` (not yet switched).
    pub fn request_select_targets(&mut self, next_targets: Vec<PropertyTargetSnapshot>) -> bool {
        let same_ids_and_revs = self.grid.targets().len() == next_targets.len()
            && self
                .grid
                .targets()
                .iter()
                .zip(next_targets.iter())
                .all(|(a, b)| a.target_id == b.target_id && a.revision == b.revision);
        if same_ids_and_revs && self.pending_switch.is_none() {
            return true;
        }
        if self.has_dirty_draft() {
            self.pending_switch = Some(next_targets);
            return false;
        }
        self.force_set_targets(next_targets);
        true
    }

    /// Starts an async save/validation ticket bound to `(entity_id, expected_revision)` of every target.
    pub fn begin_save_validation(&mut self) -> Option<InspectorValidationTicket> {
        if self.dirty_patches.is_empty() || self.in_flight.is_some() {
            return None;
        }
        self.next_ticket_seq += 1;
        let seq = self.next_ticket_seq;
        let stamps: Vec<PropertyTargetStamp> = self
            .grid
            .targets()
            .iter()
            .map(|t| PropertyTargetStamp {
                target_id: t.target_id.clone(),
                expected_revision: t.revision,
            })
            .collect();
        let patches: Vec<PropertyBatchPatch> = self.dirty_patches.values().cloned().collect();
        let ticket = InspectorValidationTicket {
            ticket_seq: seq,
            entity_stamps: stamps,
            patches,
        };
        self.in_flight = Some(ticket.clone());
        self.banner_error = None;
        Some(ticket)
    }

    /// Resolves the dirty-draft target switch prompt (`Save` / `Discard` / `Keep editing`).
    pub fn resolve_pending_switch(
        &mut self,
        choice: InspectorSwitchChoice,
    ) -> Option<InspectorValidationTicket> {
        match choice {
            InspectorSwitchChoice::KeepEditing => {
                self.pending_switch = None;
                self.switch_after_in_flight = None;
                None
            }
            InspectorSwitchChoice::DiscardAndSwitch => {
                if let Some(next) = self.pending_switch.take() {
                    self.force_set_targets(next);
                } else {
                    self.dirty_patches.clear();
                    self.in_flight = None;
                    self.banner_error = None;
                }
                None
            }
            InspectorSwitchChoice::SaveAndSwitch => {
                let next = self.pending_switch.take();
                self.switch_after_in_flight = next;
                if let Some(existing) = &self.in_flight {
                    Some(existing.clone())
                } else {
                    self.begin_save_validation()
                }
            }
        }
    }

    pub fn discard_draft(&mut self) {
        self.dirty_patches.clear();
        self.in_flight = None;
        self.switch_after_in_flight = None;
        self.pending_switch = None;
        self.banner_error = None;
    }

    fn ticket_matches_current_targets(&self, ticket: &InspectorValidationTicket) -> bool {
        let Some(active) = &self.in_flight else {
            return false;
        };
        if active.ticket_seq != ticket.ticket_seq {
            return false;
        }
        let cur = self.grid.targets();
        cur.len() == ticket.entity_stamps.len()
            && cur
                .iter()
                .zip(ticket.entity_stamps.iter())
                .all(|(t, s)| t.target_id == s.target_id && t.revision == s.expected_revision)
    }

    /// Completes an async validation/save ticket. If the user already switched to target `B`
    /// or target `A`'s revision changed externally, discards `A`'s late result cleanly!
    pub fn complete_validation(
        &mut self,
        ticket: &InspectorValidationTicket,
        result: Result<Vec<PropertyTargetSnapshot>, String>,
    ) -> InspectorAsyncOutcome {
        if !self.ticket_matches_current_targets(ticket) {
            return InspectorAsyncOutcome::DiscardedStale;
        }
        self.in_flight = None;
        match result {
            Ok(updated_targets) => {
                self.dirty_patches.clear();
                self.banner_error = None;
                if let Some(next_targets) = self.switch_after_in_flight.take() {
                    self.pending_switch = None;
                    self.grid.set_targets(next_targets);
                    InspectorAsyncOutcome::Applied {
                        switched_to_pending: true,
                    }
                } else {
                    self.grid.set_targets(updated_targets);
                    InspectorAsyncOutcome::Applied {
                        switched_to_pending: false,
                    }
                }
            }
            Err(err) => {
                // Keep `pending_switch` or restore `switch_after_in_flight` back to `pending_switch`
                // so the user never loses their draft or choice!
                if let Some(deferred) = self.switch_after_in_flight.take() {
                    self.pending_switch = Some(deferred);
                }
                self.banner_error = Some(err.clone());
                InspectorAsyncOutcome::FailedOnCurrent { error: err }
            }
        }
    }
}

pub fn sample_c3_property_descriptors() -> Vec<PropertyDescriptor> {
    vec![
        PropertyDescriptor::text("label", "Display Label", "Identity", "Operator title")
            .with_description("Localized node or table display label."),
        PropertyDescriptor::number(
            "parallelism",
            "Parallelism",
            "Execution",
            Some(1.0),
            Some(64.0),
            1.0,
        )
        .with_description("Worker shard concurrency (1..64)."),
        PropertyDescriptor::number(
            "timeout_sec",
            "Timeout (s)",
            "Execution",
            Some(0.5),
            Some(300.0),
            0.5,
        ),
        PropertyDescriptor::boolean("checkpoint", "Incremental Checkpoint", "Reliability"),
        PropertyDescriptor::enumeration(
            "codec",
            "Wire Codec",
            "Reliability",
            vec![
                SelectOption::new("arrow-ipc", "Arrow IPC"),
                SelectOption::new("parquet-zstd", "Parquet Zstandard"),
                SelectOption::disabled("legacy-avro", "Legacy Avro (Deprecated)"),
            ],
        ),
    ]
}

pub fn sample_c3_targets_mixed() -> (PropertyTargetSnapshot, PropertyTargetSnapshot) {
    let a = PropertyTargetSnapshot::new("n-norm", "特征归一化 Normalize", 1)
        .with_value(
            "label",
            PropertyValue::Text("特征归一化 Normalize".to_owned()),
        )
        .with_value("parallelism", PropertyValue::Number(1.0))
        .with_value("timeout_sec", PropertyValue::Number(15.0))
        .with_value("checkpoint", PropertyValue::Bool(true))
        .with_value("codec", PropertyValue::Enum("arrow-ipc".to_owned()));

    let b = PropertyTargetSnapshot::new("n-audit", "异常检测 AnomalyGate", 1)
        .with_value(
            "label",
            PropertyValue::Text("异常检测 AnomalyGate".to_owned()),
        )
        .with_value("parallelism", PropertyValue::Number(2.0))
        .with_value("timeout_sec", PropertyValue::Number(15.0))
        .with_value("checkpoint", PropertyValue::Bool(false))
        .with_value("codec", PropertyValue::Enum("arrow-ipc".to_owned()));

    (a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_rename_guards_ime_preserves_rejected_draft_cleans_deleted_target_and_respects_blur_policy(
    ) {
        let mut st = InlineRenameState::new("node-a", "特征归一化", 7);
        assert!(st.begin_edit());
        st.update_draft("特征归一化_v2");

        // 1. IME preedit Enter must NOT exit edit mode or emit a commit ticket!
        st.set_composing(true);
        assert_eq!(st.on_enter(), InlineRenameOutcome::HandledByIme);
        assert!(st.is_editing());

        // 2. Composing finished -> Enter emits 1 commit ticket; server rejection preserves draft & error!
        st.set_composing(false);
        let ticket = match st.on_enter() {
            InlineRenameOutcome::CommitRequested(t) => t,
            other => panic!("expected CommitRequested, got {other:?}"),
        };
        assert_eq!(ticket.expected_revision, 7);
        assert_eq!(ticket.proposed_name, "特征归一化_v2");
        assert!(st.reject_commit(&ticket, "Duplicate operator name in stage"));
        assert!(st.is_editing());
        assert_eq!(st.draft(), Some("特征归一化_v2"));
        assert_eq!(st.error(), Some("Duplicate operator name in stage"));

        // 3. Target deleted while editing -> cleans up and blocks late callbacks from writing to a new node!
        let stale_ticket = match st.on_enter() {
            InlineRenameOutcome::CommitRequested(t) => t,
            other => panic!("expected retry CommitRequested, got {other:?}"),
        };
        assert!(st.notify_target_deleted("node-a"));
        assert!(!st.is_editing());
        st.bind_target("node-b", "新节点 NodeB", 1);
        assert!(
            !st.accept_commit(&stale_ticket, "特征归一化_v2", 8),
            "stale callback for deleted node-a must never overwrite node-b"
        );
        assert_eq!(st.committed_name(), "新节点 NodeB");

        // 4. Configurable blur policies (`CancelOnBlur` vs `CommitOnBlur`) & `Escape`:
        st.set_blur_policy(InlineRenameBlurPolicy::CancelOnBlur);
        assert!(st.begin_edit());
        st.update_draft("临时草稿");
        assert_eq!(
            st.on_blur(),
            InlineRenameOutcome::Cancelled {
                target_id: "node-b".to_owned(),
                restored_name: "新节点 NodeB".to_owned(),
            }
        );
        assert!(!st.is_editing());
        assert_eq!(st.committed_name(), "新节点 NodeB");

        st.set_blur_policy(InlineRenameBlurPolicy::CommitOnBlur);
        assert!(st.begin_edit());
        st.update_draft("已确认节点B");
        match st.on_blur() {
            InlineRenameOutcome::CommitRequested(t2) => {
                assert!(st.accept_commit(&t2, &t2.proposed_name, 2));
            }
            other => panic!("expected CommitOnBlur CommitRequested, got {other:?}"),
        }
        assert_eq!(st.committed_name(), "已确认节点B");
    }

    #[test]
    fn property_grid_distinguishes_mixed_values_writes_zero_on_noop_and_batches_single_edit_with_readonly_policy(
    ) {
        let mut grid = PropertyGridState::default();
        grid.set_descriptors(sample_c3_property_descriptors());
        let (a, mut b) = sample_c3_targets_mixed();
        grid.set_targets(vec![a.clone(), b.clone()]);

        // `A=1, B=2` resolves to `Mixed`, while `timeout_sec` (`15.0` on both) is `Uniform(15.0)`:
        assert_eq!(
            grid.resolve_value("parallelism"),
            ResolvedPropertyValue::Mixed
        );
        assert_eq!(
            grid.resolve_value("timeout_sec"),
            ResolvedPropertyValue::Uniform(PropertyValue::Number(15.0))
        );

        // Opening + closing without editing emits 0 patches; uniform unchanged value emits `Ok(None)`:
        assert_eq!(
            grid.build_batch_edit("timeout_sec", PropertyValue::Number(15.0)),
            Ok(None)
        );

        // Batch edit `A=1, B=2` -> `3`: emits strictly 1 patch touching ONLY `parallelism`!
        let mut targets = vec![a.clone(), b.clone()];
        let patch = grid
            .build_batch_edit("parallelism", PropertyValue::Number(3.0))
            .expect("valid batch edit")
            .expect("non-noop patch");
        assert_eq!(patch.key, "parallelism");
        assert_eq!(patch.writable_targets.len(), 2);
        assert_eq!(apply_property_patch_to_targets(&mut targets, &patch), 2);
        assert_eq!(
            targets[0].values.get("parallelism"),
            Some(&PropertyValue::Number(3.0))
        );
        assert_eq!(
            targets[1].values.get("parallelism"),
            Some(&PropertyValue::Number(3.0))
        );
        assert_eq!(
            targets[0].values.get("label"),
            Some(&PropertyValue::Text("特征归一化 Normalize".to_owned()))
        );

        // Partial read-only target policy (`RejectAll` vs `ApplyWritableOnly`):
        b.read_only_keys.insert("parallelism".to_owned());
        grid.set_targets(vec![a, b]);
        grid.set_partial_read_only_policy(PartialReadOnlyPolicy::RejectAll);
        assert_eq!(
            grid.build_batch_edit("parallelism", PropertyValue::Number(4.0)),
            Err(PropertyCommitReject::PartialTargetsReadOnly {
                writable: vec!["n-norm".to_owned()],
                read_only: vec!["n-audit".to_owned()],
            })
        );

        grid.set_partial_read_only_policy(PartialReadOnlyPolicy::ApplyWritableOnly);
        let partial_patch = grid
            .build_batch_edit("parallelism", PropertyValue::Number(4.0))
            .expect("ApplyWritableOnly succeeds")
            .expect("patch");
        assert_eq!(partial_patch.writable_targets.len(), 1);
        assert_eq!(partial_patch.writable_targets[0].target_id, "n-norm");
        assert_eq!(
            partial_patch.skipped_read_only_targets,
            vec!["n-audit".to_owned()]
        );
    }

    #[test]
    fn inspector_panel_guards_dirty_switch_and_discards_late_async_validation_from_previous_target()
    {
        let mut panel = InspectorPanelState::default();
        panel.set_descriptors(sample_c3_property_descriptors());
        let (a, b) = sample_c3_targets_mixed();
        panel.force_set_targets(vec![a.clone()]);

        // Edit target A -> start async validation `ticket_a`:
        assert_eq!(
            panel.stage_edit("parallelism", PropertyValue::Number(8.0)),
            Ok(true)
        );
        assert!(panel.has_dirty_draft());

        // Attempt to select target B while A is dirty -> blocked behind pending switch confirmation!
        assert!(!panel.request_select_targets(vec![b.clone()]));
        assert!(panel.has_pending_target_switch());

        // Path 1: `KeepEditing` keeps target A and its draft intact:
        assert!(panel
            .resolve_pending_switch(InspectorSwitchChoice::KeepEditing)
            .is_none());
        assert!(!panel.has_pending_target_switch());
        assert_eq!(
            panel.effective_value("parallelism"),
            ResolvedPropertyValue::Uniform(PropertyValue::Number(8.0))
        );

        // Start async validation for A, then request switch to B and choose `DiscardAndSwitch`:
        let ticket_a = panel.begin_save_validation().expect("ticket_a");
        assert!(!panel.request_select_targets(vec![b.clone()]));
        assert!(panel
            .resolve_pending_switch(InspectorSwitchChoice::DiscardAndSwitch)
            .is_none());
        assert_eq!(panel.grid().targets()[0].target_id, "n-audit");

        // Late async failure AND late async success for `ticket_a` arrive AFTER B is active ->
        // MUST be discarded without polluting B!
        assert_eq!(
            panel.complete_validation(&ticket_a, Err("Stale A server error".to_owned())),
            InspectorAsyncOutcome::DiscardedStale
        );
        assert_eq!(panel.banner_error(), None);
        assert_eq!(
            panel.effective_value("parallelism"),
            ResolvedPropertyValue::Uniform(PropertyValue::Number(2.0))
        );

        // Path 3: `SaveAndSwitch` on B -> A:
        assert_eq!(
            panel.stage_edit("parallelism", PropertyValue::Number(16.0)),
            Ok(true)
        );
        assert!(!panel.request_select_targets(vec![a.clone()]));
        let ticket_b = panel
            .resolve_pending_switch(InspectorSwitchChoice::SaveAndSwitch)
            .expect("ticket_b");
        let mut updated_b = b;
        let _ = apply_property_patch_to_targets(
            std::slice::from_mut(&mut updated_b),
            &ticket_b.patches[0],
        );
        assert_eq!(
            panel.complete_validation(&ticket_b, Ok(vec![updated_b])),
            InspectorAsyncOutcome::Applied {
                switched_to_pending: true
            }
        );
        assert_eq!(panel.grid().targets()[0].target_id, "n-norm");
        assert!(!panel.has_dirty_draft());
    }
}
