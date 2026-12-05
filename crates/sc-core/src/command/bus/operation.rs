//! Trusted immutable operation policy and data-only pre-effect checkpoints.
use super::CommandBus;
use crate::command::{
    CommandId, CommandMutation, CommandMutationGroup, CommandOperationDemand,
    CommandOperationLimitError, CommandOperationLimits, CommandProgress, CommandProgressDecision,
    CommandProgressError, CommandProgressObserver, CommandProgressPhase,
};
use crate::design::{
    charge_design_garment_resources, DesignGarment, DesignResourceLimitError, DesignResourceLimits,
    DesignResourceMeter, DesignResourceSource,
};
use core::{fmt, num::NonZeroUsize};

/// Original setup/admission/cancellation refusal, before a metadata effect is published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandControlError {
    /// Trusted composition root has not installed explicit operation policy.
    LimitsNotInstalled,
    /// Installed policy is immutable for this owner's lifetime, including after accepted retries.
    LimitsAlreadyInstalled,
    /// Trusted composition root has not installed explicit logical model policy.
    ModelLimitsNotInstalled,
    /// Installed logical model policy cannot be replaced for this owner's lifetime.
    ModelLimitsAlreadyInstalled,
    /// Trusted composition root has not installed explicit logical retained-content policy.
    RetainedLimitsNotInstalled,
    /// Installed retained-content policy cannot be replaced for this owner's lifetime.
    RetainedLimitsAlreadyInstalled,
    /// Original actual model resource refusal, after authority and snapshot binding.
    Model(DesignResourceLimitError),
    /// Original complete private retained-content refusal, after exact authority/snapshot binding.
    Retained(DesignResourceLimitError),
    /// Original submitted metadata demand exceeds host policy.
    Input(CommandOperationLimitError),
    /// Host requested cancellation at this actual pre-effect checkpoint.
    Cancelled {
        /// Exact phase-local counts and original member context observed before refusing.
        progress: CommandProgress,
    },
    /// Internal progress producer supplied an empty phase rather than a positive denominator.
    EmptyProgress {
        /// Actual attempted named phase.
        phase: CommandProgressPhase,
    },
    /// Original invalid phase-fraction cause; never clip or fabricate a denominator.
    Progress(CommandProgressError),
}
impl fmt::Display for CommandControlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "operation control refused: {self:?}")
    }
}
impl std::error::Error for CommandControlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Input(issue) => Some(issue),
            Self::Model(issue) | Self::Retained(issue) => Some(issue),
            Self::Progress(issue) => Some(issue),
            _ => None,
        }
    }
}

impl<H, A> CommandBus<H, A> {
    /// Install host-chosen metadata policy exactly once; neither requests nor observers can replace it.
    /// Read-only Piece inspection needs no policy. Costly metadata paths also require model and retained policies.
    /// This changes no Design, grant, revision, reserve, audit or history and confers no authority.
    /// # Errors
    /// Returns LimitsAlreadyInstalled, retaining the original policy unchanged.
    pub fn install_operation_limits(
        &mut self,
        limits: CommandOperationLimits,
    ) -> Result<(), CommandControlError> {
        if self.operation_limits.is_some() {
            return Err(CommandControlError::LimitsAlreadyInstalled);
        }
        self.operation_limits = Some(limits);
        Ok(())
    }
    /// Install explicit logical model limits exactly once, without traversing private state.
    /// Costly metadata paths require operation, model and retained policies. Piece inspection requires
    /// none. This setter grants no authority and performs no validation, clone or host callback.
    /// Current and history-alternative roots are admitted after exact authority/snapshot binding.
    /// Current/prospective model and current retained checks are implemented; prospective retained work remains.
    /// # Errors
    /// Returns ModelLimitsAlreadyInstalled, preserving the original policy unchanged.
    pub fn install_model_limits(
        &mut self,
        limits: DesignResourceLimits,
    ) -> Result<(), CommandControlError> {
        if self.model_limits.is_some() {
            return Err(CommandControlError::ModelLimitsAlreadyInstalled);
        }
        self.model_limits = Some(limits);
        Ok(())
    }
    /// Install explicit logical retained-content limits exactly once, without traversing private state.
    /// Costly metadata paths require operation, model and retained policies; Piece inspection needs none.
    /// This setter changes no model, reserve, journal, history or grant and invokes no host callback.
    /// Current private composition/admission is implemented; prospective retained admission remains owned;
    /// installing this policy is configuration, not a resource admission or retained-state certificate.
    /// # Errors
    /// Returns RetainedLimitsAlreadyInstalled, preserving the original policy unchanged.
    pub fn install_retained_limits(
        &mut self,
        limits: DesignResourceLimits,
    ) -> Result<(), CommandControlError> {
        if self.retained_limits.is_some() {
            return Err(CommandControlError::RetainedLimitsAlreadyInstalled);
        }
        self.retained_limits = Some(limits);
        Ok(())
    }
    pub(super) fn require_retained_limits(
        &self,
    ) -> Result<DesignResourceLimits, CommandControlError> {
        self.retained_limits
            .ok_or(CommandControlError::RetainedLimitsNotInstalled)
    }

    pub(super) fn require_model_limits(&self) -> Result<DesignResourceLimits, CommandControlError> {
        self.model_limits
            .ok_or(CommandControlError::ModelLimitsNotInstalled)
    }
    pub(super) fn admit_mutation(
        &self,
        mutation: &CommandMutation,
    ) -> Result<CommandOperationDemand, CommandControlError> {
        let demand = self
            .operation_limits
            .as_ref()
            .ok_or(CommandControlError::LimitsNotInstalled)?
            .check_mutation(mutation)
            .map_err(CommandControlError::Input)?;
        self.require_model_limits()?;
        self.require_retained_limits()?;
        Ok(demand)
    }
    pub(super) fn admit_group(
        &self,
        group: &CommandMutationGroup,
    ) -> Result<CommandOperationDemand, CommandControlError> {
        let demand = self
            .operation_limits
            .as_ref()
            .ok_or(CommandControlError::LimitsNotInstalled)?
            .check_group(group)
            .map_err(CommandControlError::Input)?;
        self.require_model_limits()?;
        self.require_retained_limits()?;
        Ok(demand)
    }
}

pub(super) fn admit_model<H: DesignResourceSource>(
    state: &DesignGarment<H>,
    limits: DesignResourceLimits,
) -> Result<(), CommandControlError> {
    let mut meter = DesignResourceMeter::new(limits);
    charge_design_garment_resources(state, &mut meter).map_err(CommandControlError::Model)?;
    meter.finish().map_err(CommandControlError::Model)?;
    Ok(())
}

pub(super) fn admit_length_replacement<H: DesignResourceSource>(
    state: &DesignGarment<H>,
    limits: DesignResourceLimits,
    replacement: &crate::value::LengthDeclaration,
) -> Result<(), CommandControlError> {
    let mut meter = DesignResourceMeter::new(limits);
    crate::design::charge_garment_length_replacement(state, replacement, &mut meter)
        .map_err(CommandControlError::Model)?;
    meter.finish().map_err(CommandControlError::Model)?;
    Ok(())
}

pub(super) fn admit_draft_replacement<H: DesignResourceSource>(
    state: &DesignGarment<H>,
    limits: DesignResourceLimits,
    document: &str,
    rows: Option<&[crate::ontology::AuthoredDraftPiece]>,
    structure: Option<&crate::design::DesignStructure>,
    materials: Option<&crate::ontology::MaterialInventory>,
) -> Result<(), CommandControlError> {
    let mut meter = DesignResourceMeter::new(limits);
    crate::design::charge_garment_draft_replacement(
        state, document, rows, structure, materials, &mut meter,
    )
    .map_err(CommandControlError::Model)?;
    meter.finish().map_err(CommandControlError::Model)?;
    Ok(())
}

pub(super) fn admit_material_assignment<H: DesignResourceSource>(
    state: &DesignGarment<H>,
    limits: DesignResourceLimits,
    pieces: &[crate::ontology::EntityId],
    assignment: &crate::ontology::MaterialAssignment,
) -> Result<(), CommandControlError> {
    let mut meter = DesignResourceMeter::new(limits);
    crate::design::charge_garment_material_assignment(state, pieces, assignment, &mut meter)
        .map_err(CommandControlError::Model)?;
    meter.finish().map_err(CommandControlError::Model)?;
    Ok(())
}

pub(super) fn admit_notch_append<H: DesignResourceSource>(
    state: &DesignGarment<H>,
    limits: DesignResourceLimits,
    notch: &crate::ontology::Notch,
) -> Result<(), CommandControlError> {
    let mut meter = DesignResourceMeter::new(limits);
    crate::design::charge_garment_notch_append(state, notch, &mut meter)
        .map_err(CommandControlError::Model)?;
    meter.finish().map_err(CommandControlError::Model)?;
    Ok(())
}

pub(super) fn admit_successor_revision<H: DesignResourceSource>(
    state: &DesignGarment<H>,
    limits: DesignResourceLimits,
    maximum_issued: &crate::command::DesignRevision,
) -> Result<(), CommandControlError> {
    let mut meter = DesignResourceMeter::new(limits);
    crate::design::charge_garment_successor_revision(state, maximum_issued, &mut meter)
        .map_err(CommandControlError::Model)?;
    meter.finish().map_err(CommandControlError::Model)?;
    Ok(())
}

pub(super) fn checkpoint(
    observer: &dyn CommandProgressObserver,
    phase: CommandProgressPhase,
    completed: usize,
    total: usize,
    member: Option<(usize, CommandId)>,
) -> Result<(), CommandControlError> {
    let total = NonZeroUsize::new(total).ok_or(CommandControlError::EmptyProgress { phase })?;
    let progress = CommandProgress::new(phase, completed, total, member)
        .map_err(CommandControlError::Progress)?;
    match observer.observe(&progress) {
        CommandProgressDecision::Continue => Ok(()),
        CommandProgressDecision::Cancel => Err(CommandControlError::Cancelled { progress }),
    }
}
pub(super) fn group_checkpoint<E>(
    group: &CommandMutationGroup,
    observer: &dyn CommandProgressObserver,
    phase: CommandProgressPhase,
    completed: usize,
    total: usize,
    member: Option<(usize, CommandId)>,
) -> Result<(), super::CommandGroupPreviewError<E>> {
    checkpoint(observer, phase, completed, total, member)
        .map_err(|issue| super::CommandGroupPreviewError::control(group.id(), issue))
}
