//! Atomic in-memory metadata publication; replay/audit are private to this owner's lifetime.
use super::{
    difference, CommandBus, CommandGroupPreview, CommandGroupPreviewError, CommandHistoryChange,
    CommandPreviewError,
};
use crate::command::CommandHistoryDirection;
use crate::command::{CommandProgressObserver, CommandProgressPhase as Phase};
use crate::{
    command::{
        CommandActorClaim, CommandAuthoritySource, CommandAuthorizationMode, CommandGroupId,
        CommandId, CommandIdempotencyKey, CommandMutationGroup, DesignRevision,
    },
    design::{DesignGarment, DesignInputs, DesignReferenceHost, DesignSewing, DesignStructure},
    ontology::EntityId,
};
use core::{fmt, num::NonZeroUsize};
use std::{collections::TryReserveError, time::SystemTime};

/// Exact chronological effect identity within this owner, independent of restored model revisions.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommandAuditSequence(DesignRevision);
impl CommandAuditSequence {
    /// The sequence at a stated count, to resume after a reopen.
    #[must_use]
    pub const fn from_revision(count: DesignRevision) -> Self {
        Self(count)
    }
    /// The count as a revision-shaped number, to save it.
    #[must_use]
    pub const fn as_revision(&self) -> &DesignRevision {
        &self.0
    }
    pub(super) fn successor_resource_bits(&self) -> Option<u64> {
        let Self(revision) = self;
        revision.successor_resource_bits()
    }
    pub(super) fn resource_bits(&self) -> u64 {
        let Self(revision) = self;
        revision.resource_bits()
    }
    pub(super) fn successor(&self) -> Self {
        Self(self.0.successor())
    }
}
impl fmt::Display for CommandAuditSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Actual accepted metadata changes at one freshly issued revision; no geometry/release verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandGroupCommit {
    changes: CommandGroupPreview,
    revision: DesignRevision,
    history: CommandHistoryChange,
}
impl CommandGroupCommit {
    pub(super) fn resource_parts(
        &self,
    ) -> (&CommandGroupPreview, &DesignRevision, &CommandHistoryChange) {
        let Self {
            changes,
            revision,
            history,
        } = self;
        (changes, revision, history)
    }
    /// Original base-revision step/net report from actual validated preparation.
    #[must_use]
    pub const fn changes(&self) -> &CommandGroupPreview {
        &self.changes
    }
    /// Actual represented revision after this complete group's publication.
    #[must_use]
    pub const fn revision(&self) -> &DesignRevision {
        &self.revision
    }
    /// Actual oldest undo eviction and redo-branch discard caused by this new authoring act.
    #[must_use]
    pub const fn history(&self) -> &CommandHistoryChange {
        &self.history
    }
}

/// Immutable append-only record for one accepted authoring group, never an undo-history record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandAuditEntry {
    sequence: CommandAuditSequence,
    request: CommandMutationGroup,
    commit: CommandGroupCommit,
    grant: EntityId,
    checked_at: SystemTime,
}
impl CommandAuditEntry {
    pub(super) fn resource_parts(
        &self,
    ) -> (
        &CommandAuditSequence,
        &CommandMutationGroup,
        &CommandGroupCommit,
    ) {
        let Self {
            sequence,
            request,
            commit,
            grant,
            checked_at,
        } = self;
        crate::command::resource::fixed(grant);
        crate::command::resource::fixed(checked_at);
        (sequence, request, commit)
    }
    /// Actual chronological effect sequence; exact retries retain their original value.
    #[must_use]
    pub const fn sequence(&self) -> &CommandAuditSequence {
        &self.sequence
    }
    /// Exact original contexts, arguments, keys and order, including within-group aliases.
    #[must_use]
    pub const fn request(&self) -> &CommandMutationGroup {
        &self.request
    }
    /// Original initiating actor/principal, freshly authenticated at the actual effect boundary.
    #[must_use]
    pub const fn actor(&self) -> CommandActorClaim {
        self.request.context().actor()
    }
    /// Actual complete publication result and diagnostics for this authoring act.
    #[must_use]
    pub const fn commit(&self) -> &CommandGroupCommit {
        &self.commit
    }
    /// Original complete Commit grant selected immediately before publication.
    #[must_use]
    pub const fn grant(&self) -> EntityId {
        self.grant
    }
    /// Actual final trusted authorization observation, never a caller timestamp.
    #[must_use]
    pub const fn checked_at(&self) -> SystemTime {
        self.checked_at
    }
}

/// Authorized publication or explicit exact replay of the first immutable accepted result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandGroupCommitResult {
    entry: CommandAuditEntry,
    replayed: bool,
}
impl CommandGroupCommitResult {
    pub(super) fn resource_entry(&self) -> &CommandAuditEntry {
        let Self { entry, replayed } = self;
        crate::command::resource::fixed(replayed);
        entry
    }
    /// Original accepted record; an exact replay neither rewrites it nor adds another entry.
    #[must_use]
    pub const fn entry(&self) -> &CommandAuditEntry {
        &self.entry
    }
    /// True only when the exact original group was already committed by this bus owner.
    #[must_use]
    pub const fn is_replay(&self) -> bool {
        self.replayed
    }
}

#[derive(Clone)]
struct PendingAuditEntry {
    sequence: CommandAuditSequence,
    request: CommandMutationGroup,
    commit: CommandGroupCommit,
}
impl PendingAuditEntry {
    fn finish(self, grant: EntityId, checked_at: SystemTime) -> CommandAuditEntry {
        CommandAuditEntry {
            sequence: self.sequence,
            request: self.request,
            commit: self.commit,
            grant,
            checked_at,
        }
    }
}

pub(super) struct CommandJournal {
    limit: NonZeroUsize,
    initial_revision: DesignRevision,
    maximum_revision: DesignRevision,
    pub(super) sequence: CommandAuditSequence,
    pub(super) entries: Vec<CommandAuditEntry>,
}

impl CommandJournal {
    pub(super) fn charge_after_history_resources(
        &self,
        owner: EntityId,
        sink: &mut dyn crate::design::DesignResourceSink,
    ) -> Result<(), crate::design::DesignResourceLimitError> {
        let Self {
            limit,
            initial_revision,
            maximum_revision,
            sequence,
            entries,
        } = self;
        crate::command::resource::fixed(limit);
        sink.charge_counter_bits(
            initial_revision.resource_bits(),
            super::retained::location(owner, "retained.journal.initial_revision"),
        )?;
        sink.charge_counter_bits(
            maximum_revision.resource_bits(),
            super::retained::location(owner, "retained.journal.maximum_revision"),
        )?;
        crate::design::charge_revision_bits(
            sequence.successor_resource_bits(),
            sink,
            super::retained::location(owner, "retained.journal.sequence"),
        )?;
        sink.charge_entries(
            entries.len(),
            super::retained::location(owner, "retained.journal.entries"),
        )?;
        for entry in entries {
            super::resource::charge_command_audit_entry_resources(entry, sink)?;
        }
        Ok(())
    }
    pub(super) fn resource_maximum_revision(&self) -> &DesignRevision {
        let Self {
            limit: _,
            initial_revision: _,
            maximum_revision,
            sequence: _,
            entries: _,
        } = self;
        maximum_revision
    }
    pub(super) fn charge_after_authoring_resources<H>(
        &self,
        owner: EntityId,
        request: &CommandMutationGroup,
        changes: &CommandGroupPreview,
        history: Option<&super::history::History<H>>,
        sink: &mut dyn crate::design::DesignResourceSink,
    ) -> Result<(), crate::design::DesignResourceLimitError> {
        let Self {
            limit,
            initial_revision,
            maximum_revision,
            sequence,
            entries,
        } = self;
        crate::command::resource::fixed(limit);
        sink.charge_counter_bits(
            initial_revision.resource_bits(),
            super::retained::location(owner, "retained.journal.initial_revision"),
        )?;
        super::retained::charge_successor_revision(
            maximum_revision,
            sink,
            super::retained::location(owner, "retained.journal.maximum_revision"),
        )?;
        crate::design::charge_revision_bits(
            sequence.successor_resource_bits(),
            sink,
            super::retained::location(owner, "retained.journal.sequence"),
        )?;
        super::retained::charge_appended_entries(
            entries.len(),
            sink,
            super::retained::location(owner, "retained.journal.entries"),
        )?;
        for entry in entries {
            super::resource::charge_command_audit_entry_resources(entry, sink)?;
        }
        let group = request.id().entity_id();
        crate::design::charge_revision_bits(
            sequence.successor_resource_bits(),
            sink,
            super::retained::location(group, "records.authoring.sequence"),
        )?;
        crate::command::charge_command_mutation_group_resources(request, sink)?;
        super::resource::charge_command_group_preview_resources(changes, sink)?;
        super::retained::charge_successor_revision(
            maximum_revision,
            sink,
            super::retained::location(group, "records.commit.revision"),
        )?;
        if let Some(history) = history {
            history.charge_authoring_change_resources(group, sink)?;
        } else {
            sink.charge_entries(
                0,
                super::retained::location(group, "records.commit.discarded_redo"),
            )?;
        }
        Ok(())
    }
    pub(super) fn charge_resources(
        &self,
        owner: EntityId,
        sink: &mut dyn crate::design::DesignResourceSink,
    ) -> Result<(), crate::design::DesignResourceLimitError> {
        let Self {
            limit,
            initial_revision,
            maximum_revision,
            sequence,
            entries,
        } = self;
        crate::command::resource::fixed(limit);
        sink.charge_counter_bits(
            initial_revision.resource_bits(),
            super::retained::location(owner, "retained.journal.initial_revision"),
        )?;
        sink.charge_counter_bits(
            maximum_revision.resource_bits(),
            super::retained::location(owner, "retained.journal.maximum_revision"),
        )?;
        sink.charge_counter_bits(
            sequence.resource_bits(),
            super::retained::location(owner, "retained.journal.sequence"),
        )?;
        sink.charge_entries(
            entries.len(),
            super::retained::location(owner, "retained.journal.entries"),
        )?;
        for entry in entries {
            super::resource::charge_command_audit_entry_resources(entry, sink)?;
        }
        Ok(())
    }
}

/// Actual accepted authoring or history action that changed the represented snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRevisionChange {
    /// Actual common authoring/history effect order, independent of timestamps or restored counters.
    pub sequence: CommandAuditSequence,
    /// Undo/Redo traversal, or None for a fresh authoring group.
    pub direction: Option<CommandHistoryDirection>,
    /// Original accepted containing group.
    pub group: CommandGroupId,
    /// Actual resulting revision from that group.
    pub revision: DesignRevision,
    /// First-occurrence commands in submitted order; retry aliases did not edit again.
    pub commands: Vec<CommandId>,
}

/// Atomic refusal before model/reserve/journal publication; original preparation causes survive.
#[derive(Debug)]
pub enum CommandGroupCommitError<E> {
    /// Original authority, binding, member or final semantic-integrity cause.
    Preparation(Box<CommandGroupPreviewError<E>>),
    /// Exact revision mismatch with actual ordered state-change events available in this owner.
    Precondition {
        /// Original group/revision mismatch retaining exact requested/current counters.
        issue: Box<CommandGroupPreviewError<E>>,
        /// Earliest revision for which this in-memory journal records subsequent changes.
        history_from: DesignRevision,
        /// Actual state-change events after that snapshot's original creation, in audit order.
        changes: Vec<CommandRevisionChange>,
    },
    /// This owner lacks an explicit finite audit capacity.
    EditsNotConfigured {
        /// Original requested group.
        group: CommandGroupId,
    },
    /// Original group id already names a different accepted request.
    GroupConflict {
        /// Reused original group identity.
        group: CommandGroupId,
    },
    /// An actor's key already belongs to another accepted group; partial-group replay is refused.
    KeyConflict {
        /// Requested containing group.
        group: CommandGroupId,
        /// Original conflicting member position.
        index: usize,
        /// Original submitted key.
        key: CommandIdempotencyKey,
        /// First accepted containing group.
        previous: CommandGroupId,
    },
    /// No new authoring record fits; exact authorized replay still works at this bound.
    JournalFull {
        /// Requested group.
        group: CommandGroupId,
        /// Explicit host-configured maximum accepted groups.
        limit: usize,
    },
    /// Actual journal/history allocation refusal before publication.
    JournalAllocation {
        /// Requested group.
        group: CommandGroupId,
        /// Original allocation cause.
        issue: TryReserveError,
    },
    /// Concrete prepared cursor consumption exceeds the original private reserve.
    ReserveInvariant {
        /// Requested group.
        group: CommandGroupId,
        /// Actual prepared consumption count.
        consumed: usize,
    },
    /// Original actual freshly issued revision model validation/integrity cause.
    Revision {
        /// Requested group.
        group: CommandGroupId,
        /// Complete original immutable-model cause.
        issue: Box<CommandPreviewError<E>>,
    },
}
impl<E: fmt::Debug> fmt::Display for CommandGroupCommitError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "metadata group commit refused: {self:?}")
    }
}
impl<E: std::error::Error + 'static> std::error::Error for CommandGroupCommitError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Preparation(issue) => Some(issue.as_ref()),
            Self::Precondition { issue, .. } => Some(issue.as_ref()),
            Self::Revision { issue, .. } => Some(issue.as_ref()),
            Self::JournalAllocation { issue, .. } => Some(issue),
            _ => None,
        }
    }
}
impl<E> From<CommandGroupPreviewError<E>> for CommandGroupCommitError<E> {
    fn from(issue: CommandGroupPreviewError<E>) -> Self {
        Self::Preparation(Box::new(issue))
    }
}

impl<H: DesignReferenceHost, A: CommandAuthoritySource> CommandBus<H, A> {
    /// Install an edit-capable in-memory owner with an explicit finite accepted-group count bound.
    /// The journal starts empty and never discards accepted audit/replay entries. A full journal
    /// refuses new groups. with_edit_history adds bounded traversal; persistence and byte/work
    /// limits beyond submitted metadata remain separate owners. Install operation limits before use.
    /// Construction confers no authority; each effect requires fresh complete Commit permission.
    /// # Errors
    /// Returns the original identity-reserve configuration cause before installing the owner.
    pub fn with_edit_capacity(
        state: DesignGarment<H>,
        authority: A,
        identities: Vec<EntityId>,
        maximum_groups: NonZeroUsize,
    ) -> Result<Self, super::CommandIdentityError> {
        let mut bus = Self::with_identities(state, authority, identities)?;
        bus.journal = Some(CommandJournal {
            limit: maximum_groups,
            initial_revision: bus.state.inputs().revision().clone(),
            maximum_revision: bus.state.inputs().revision().clone(),
            sequence: CommandAuditSequence::default(),
            entries: Vec::new(),
        });
        Ok(bus)
    }
}
/// Why a reopened bus could not resume its issued revisions and audit sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandResumeError {
    /// This bus keeps no edit journal, so it issues nothing to resume.
    NoJournal,
    /// This bus has already issued something, and resuming would rewind it.
    AlreadyIssuing,
    /// The Design's revision is past the stated maximum, so the saved numbers disagree.
    BehindCurrent {
        /// The Design's revision.
        current: DesignRevision,
        /// The stated maximum.
        maximum: DesignRevision,
    },
}
impl fmt::Display for CommandResumeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoJournal => {
                f.write_str("this bus keeps no edit journal, so it issues nothing to resume")
            }
            Self::AlreadyIssuing => {
                f.write_str("this bus has already issued a revision, and resuming would rewind it")
            }
            Self::BehindCurrent { current, maximum } => write!(
                f,
                "the Design is at revision {current}, past the saved maximum of {maximum}"
            ),
        }
    }
}
impl std::error::Error for CommandResumeError {}

impl<H, A> CommandBus<H, A> {
    /// The highest revision issued so far. Undo moves the Design back and never lowers this.
    #[must_use]
    pub fn maximum_issued_revision(&self) -> Option<&DesignRevision> {
        self.journal
            .as_ref()
            .map(|journal| &journal.maximum_revision)
    }
    /// How many effects this bus's audit order has reached.
    #[must_use]
    pub fn audit_sequence(&self) -> Option<&CommandAuditSequence> {
        self.journal.as_ref().map(|journal| &journal.sequence)
    }
}

impl<H: crate::design::DesignResourceSource + Clone + PartialEq, A: CommandAuthoritySource>
    CommandBus<H, A>
{
    /// Continue issuing after a reopen, so a reopened Design never reissues a revision or audit number it
    /// used before. Call it once, before anything else on a newly opened bus.
    /// # Errors
    /// There is no journal, this bus has already issued something, or the maximum is behind the Design.
    pub fn resume_issuance(
        &mut self,
        maximum_issued: DesignRevision,
        sequence: CommandAuditSequence,
    ) -> Result<(), CommandResumeError> {
        let current = self.state.inputs().revision().clone();
        let journal = self.journal.as_mut().ok_or(CommandResumeError::NoJournal)?;
        if !journal.entries.is_empty() || journal.sequence != CommandAuditSequence::default() {
            return Err(CommandResumeError::AlreadyIssuing);
        }
        if maximum_issued < current {
            return Err(CommandResumeError::BehindCurrent {
                current,
                maximum: maximum_issued,
            });
        }
        journal.maximum_revision = maximum_issued;
        journal.sequence = sequence;
        Ok(())
    }

    /// Whether all three installed policies, implemented handler and finite edit capacity are present.
    /// This does not certify current authority, revision, journal room or candidate validity.
    #[must_use]
    pub fn is_commit_available(&self, command: crate::command::CommandId) -> bool {
        self.is_preview_available(command) && self.journal.is_some()
    }

    pub(super) fn revision_witness(
        &self,
        journal: &CommandJournal,
        requested: &DesignRevision,
    ) -> (DesignRevision, Vec<CommandRevisionChange>) {
        let origin = if requested > &journal.maximum_revision {
            None
        } else {
            Some(
                journal
                    .entries
                    .iter()
                    .find(|entry| entry.commit.revision() == requested)
                    .map(|entry| entry.sequence.clone())
                    .unwrap_or_default(),
            )
        };
        let mut changes: Vec<_> = journal
            .entries
            .iter()
            .filter(|entry| {
                origin
                    .as_ref()
                    .is_some_and(|sequence| &entry.sequence > sequence)
            })
            .map(|entry| CommandRevisionChange {
                sequence: entry.sequence.clone(),
                direction: None,
                group: entry.request.id(),
                revision: entry.commit.revision().clone(),
                commands: entry
                    .commit
                    .changes()
                    .steps()
                    .iter()
                    .filter(|step| step.replay_of().is_none())
                    .map(|step| step.command())
                    .collect(),
            })
            .collect();
        if let Some(history) = self.history.as_ref() {
            changes.extend(history.changes_after(origin.as_ref()));
        }
        changes.sort_by(|left, right| left.sequence.cmp(&right.sequence));
        (journal.initial_revision.clone(), changes)
    }

    /// Commit the complete supported metadata group atomically at a freshly issued revision.
    /// Pure input policy admission precedes fresh whole-group authority, Design binding and replay lookup. Exact original replay
    /// returns the first result even after the current revision advances; another request under the
    /// same group id or overlapping actor/key refuses. No partial-group replay or edit is accepted.
    /// New authoring advances the maximum-issued revision, independently of undo-restored counters.
    /// A new group stages actual candidates, validates the freshly issued model and preflights
    /// reserve/journal allocation, then refreshes complete Commit authority at the effect boundary.
    /// No fallible operation or host callback lies between model/reserve/journal publication steps.
    /// This in-memory lifetime supplies no storage, physical/geometry or transport certificate.
    /// # Errors
    /// Returns policy/admission, original authority/Design, missing edit configuration, replay conflict, exact revision,
    /// capacity, candidate/revision/allocation or final fresh authority refusal before publication.
    pub fn commit_group(
        &mut self,
        group: &CommandMutationGroup,
    ) -> Result<CommandGroupCommitResult, CommandGroupCommitError<H::Error>> {
        self.commit_group_with_progress(group, &())
    }

    /// Commit with actual pre-effect progress and cooperative atomic cancellation.
    /// The host installs immutable operation policy once; the observer cannot widen it or return a model.
    /// # Errors
    /// Preserves original commit causes and typed policy/admission/cancellation refusals before publication.
    pub fn commit_group_with_progress(
        &mut self,
        group: &CommandMutationGroup,
        observer: &dyn CommandProgressObserver,
    ) -> Result<CommandGroupCommitResult, CommandGroupCommitError<H::Error>> {
        self.admit_group(group)
            .map_err(|issue| CommandGroupPreviewError::<H::Error>::control(group.id(), issue))?;
        self.authorize_group(group, CommandAuthorizationMode::Execute)?;
        super::operation::group_checkpoint::<H::Error>(
            group,
            observer,
            Phase::Authorized,
            1,
            1,
            None,
        )?;
        let journal = self
            .journal
            .as_ref()
            .ok_or(CommandGroupCommitError::EditsNotConfigured { group: group.id() })?;
        if let Some(first) = journal
            .entries
            .iter()
            .find(|entry| entry.request.id() == group.id())
        {
            if first.request != *group {
                return Err(CommandGroupCommitError::GroupConflict { group: group.id() });
            }
            super::operation::group_checkpoint::<H::Error>(
                group,
                observer,
                Phase::Replaying,
                1,
                1,
                None,
            )?;
            return Ok(CommandGroupCommitResult {
                entry: first.clone(),
                replayed: true,
            });
        }
        for (index, mutation) in group.mutations().iter().enumerate() {
            let key = mutation.context().idempotency_key();
            if let Some(action) = self
                .history
                .as_ref()
                .and_then(|history| history.action_with_key(group.context().actor(), key))
            {
                return Err(CommandGroupCommitError::KeyConflict {
                    group: group.id(),
                    index,
                    key,
                    previous: action.request().original().id(),
                });
            }
            if let Some(first) = journal.entries.iter().find(|entry| {
                entry.actor() == group.context().actor()
                    && entry
                        .request
                        .mutations()
                        .iter()
                        .any(|prior| prior.context().idempotency_key() == key)
            }) {
                return Err(CommandGroupCommitError::KeyConflict {
                    group: group.id(),
                    index,
                    key,
                    previous: first.request.id(),
                });
            }
        }
        self.require_group_revision(group).map_err(|issue| {
            let (history_from, changes) =
                self.revision_witness(journal, group.context().expected_revision());
            CommandGroupCommitError::Precondition {
                issue: Box::new(issue),
                history_from,
                changes,
            }
        })?;
        super::operation::group_checkpoint::<H::Error>(
            group,
            observer,
            Phase::SnapshotBound,
            1,
            1,
            None,
        )?;
        if journal.entries.len() >= journal.limit.get() {
            return Err(CommandGroupCommitError::JournalFull {
                group: group.id(),
                limit: journal.limit.get(),
            });
        }
        let prepared = self.stage_group_with_progress(group, observer)?;
        let (candidate, changes, consumed) = prepared.into_parts();
        let limits = self
            .require_model_limits()
            .map_err(|issue| CommandGroupPreviewError::<H::Error>::control(group.id(), issue))?;
        super::operation::admit_successor_revision(&candidate, limits, &journal.maximum_revision)
            .map_err(|issue| CommandGroupPreviewError::<H::Error>::control(group.id(), issue))?;
        self.admit_retained_authoring(
            super::retained::AuthoringProjection {
                candidate: &candidate,
                changes: &changes,
                request: group,
            },
            observer,
        )?;
        let revision = journal.maximum_revision.successor();
        let sequence = journal.sequence.successor();
        super::operation::group_checkpoint::<H::Error>(
            group,
            observer,
            Phase::CandidateValidation,
            0,
            1,
            None,
        )?;
        let state = at_revision(&candidate, revision.clone()).map_err(|issue| {
            CommandGroupCommitError::Revision {
                group: group.id(),
                issue: Box::new(issue),
            }
        })?;
        super::operation::group_checkpoint::<H::Error>(
            group,
            observer,
            Phase::CandidateValidation,
            1,
            1,
            None,
        )?;
        super::operation::group_checkpoint::<H::Error>(
            group,
            observer,
            Phase::AllocationPreflight,
            0,
            1,
            None,
        )?;
        let identities = self.identities.after_consuming(consumed).ok_or(
            CommandGroupCommitError::ReserveInvariant {
                group: group.id(),
                consumed,
            },
        )?;
        self.journal
            .as_mut()
            .ok_or(CommandGroupCommitError::EditsNotConfigured { group: group.id() })?
            .entries
            .try_reserve(1)
            .map_err(|issue| CommandGroupCommitError::JournalAllocation {
                group: group.id(),
                issue,
            })?;
        let history = self
            .history
            .as_mut()
            .map(|history| history.prepare_commit())
            .transpose()
            .map_err(|issue| CommandGroupCommitError::JournalAllocation {
                group: group.id(),
                issue,
            })?
            .unwrap_or_default();
        let pending = PendingAuditEntry {
            sequence: sequence.clone(),
            request: group.clone(),
            commit: CommandGroupCommit {
                changes,
                revision: revision.clone(),
                history,
            },
        };
        let returned = pending.clone();
        super::operation::group_checkpoint::<H::Error>(
            group,
            observer,
            Phase::AllocationPreflight,
            1,
            1,
            None,
        )?;
        super::operation::group_checkpoint::<H::Error>(
            group,
            observer,
            Phase::ReadyToPublish,
            1,
            1,
            None,
        )?;
        let checked = self.authorize_group(group, CommandAuthorizationMode::Execute)?;
        let entry = pending.finish(checked.grant(), checked.checked_at());
        let result = CommandGroupCommitResult {
            entry: returned.finish(checked.grant(), checked.checked_at()),
            replayed: false,
        };
        let journal = self
            .journal
            .as_mut()
            .ok_or(CommandGroupCommitError::EditsNotConfigured { group: group.id() })?;
        // The sole &mut owner prevents observations between these infallible moves. Retain the old
        // host until all fields/record are published: even a host Drop cannot interrupt their update.
        let previous = core::mem::replace(&mut self.state, state);
        self.identities = identities;
        journal.maximum_revision = revision;
        journal.sequence = sequence;
        journal.entries.push(entry);
        if let Some(history) = self.history.as_mut() {
            history.record_commit(previous, group.id());
        } else {
            drop(previous);
        }
        Ok(result)
    }
}

fn at_revision<H: DesignReferenceHost + Clone + PartialEq>(
    before: &DesignGarment<H>,
    revision: DesignRevision,
) -> Result<DesignGarment<H>, CommandPreviewError<H::Error>> {
    let mut garment = before.definition().clone();
    let mut sewing = garment.sewing.into_definition();
    let mut inputs = sewing.inputs.into_definition();
    let mut structure = inputs.structure.into_definition();
    structure.revision = revision.clone();
    inputs.structure =
        DesignStructure::new(structure).map_err(|e| CommandPreviewError::Structure(Box::new(e)))?;
    sewing.inputs =
        DesignInputs::new(inputs).map_err(|e| CommandPreviewError::Inputs(Box::new(e)))?;
    garment.sewing =
        DesignSewing::new(sewing).map_err(|e| CommandPreviewError::Sewing(Box::new(e)))?;
    let after = before
        .rebuild_with_definition(garment)
        .map_err(|e| CommandPreviewError::Candidate(Box::new(e)))?;
    after
        .validate_current()
        .map_err(|e| CommandPreviewError::Candidate(Box::new(e)))?;
    difference::unchanged_noncanonical_context_at_revision(
        before,
        &after,
        &revision,
        difference::DraftingChange::None,
    )
    .map_err(CommandPreviewError::Difference)?;
    if before.inputs().inputs() != after.inputs().inputs() {
        return Err(CommandPreviewError::Difference(
            super::CommandDifferenceError::CanonicalInputs,
        ));
    }
    if before.inputs().structure().pieces() != after.inputs().structure().pieces() {
        return Err(CommandPreviewError::Difference(
            super::CommandDifferenceError::Pieces,
        ));
    }
    if before.sewing().landmarks() != after.sewing().landmarks() {
        return Err(CommandPreviewError::Difference(
            super::CommandDifferenceError::Landmarks,
        ));
    }
    Ok(after)
}

#[cfg(test)]
mod resource_tests {
    use super::*;
    #[test]
    fn audit_successor_magnitude_matches_actual_zero_carry_and_beyond_u128_counter() {
        for revision in [
            DesignRevision::initial(),
            DesignRevision::from_counter(1),
            DesignRevision::from_counter(3),
            DesignRevision::from_counter(u128::MAX),
            DesignRevision::from_counter(u128::MAX).successor(),
        ] {
            let sequence = CommandAuditSequence(revision);
            let before = sequence.clone();
            assert_eq!(
                sequence.successor_resource_bits(),
                Some(sequence.successor().resource_bits())
            );
            assert_eq!(sequence, before);
        }
    }
}
