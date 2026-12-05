//! Replacing the authored drafting document and its optional structural candidate.
use super::{
    identity::IdentityStage, CommandDifferenceError, CommandPreview, CommandPreviewError,
    PreparationBase, PreparedCommand,
};
use crate::{
    command::{ChangeDrafting, DesignRevision},
    design::{DesignGarment, DesignInputs, DesignResourceSource, DesignSewing},
    ontology::EntityId,
};

/// What replacing the drafting document would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandDraftingPreview {
    /// The design.
    pub design: EntityId,
    /// The revision it would become.
    pub revision: DesignRevision,
    /// Whether the source, authored rows or the structural model differs.
    pub changed: bool,
    /// Whether the validated Piece, physical copy or topology inventory differs.
    pub structure_changed: bool,
}

impl<H: DesignResourceSource + Clone + PartialEq> PreparationBase<'_, H> {
    pub(super) fn prepare_drafting(
        &self,
        change: &ChangeDrafting,
        identities: &IdentityStage<'_>,
    ) -> Result<PreparedCommand<H>, CommandPreviewError<H::Error>> {
        let current = self.state.inputs().structure();
        if let Some(structure) = change.structure() {
            if structure.id() != current.id() || structure.revision() != current.revision() {
                return Err(CommandPreviewError::Difference(
                    CommandDifferenceError::StructuralContext,
                ));
            }
            if structure.inputs() != current.inputs() {
                return Err(CommandPreviewError::Difference(
                    CommandDifferenceError::CanonicalInputs,
                ));
            }
        }
        let changed_source = self.state.definition().drafting != change.document();
        let rows = if changed_source {
            change.authored_draft_pieces()
        } else {
            change
                .authored_draft_pieces()
                .or(self.state.authored_draft_pieces())
        };
        let structure_changed = change
            .structure()
            .is_some_and(|structure| structure != current);
        let changed =
            changed_source || self.state.authored_draft_pieces() != rows || structure_changed;
        super::operation::admit_draft_replacement(
            self.state,
            self.limits,
            change.document(),
            rows,
            change.structure(),
        )?;
        let mut garment = self.state.definition().clone();
        if let Some(structure) = change.structure() {
            let mut sewing = garment.sewing.into_definition();
            let mut inputs = sewing.inputs.into_definition();
            inputs.structure = structure.clone();
            sewing.inputs = DesignInputs::new(inputs)
                .map_err(|error| CommandPreviewError::Inputs(Box::new(error)))?;
            garment.sewing = DesignSewing::new(sewing)
                .map_err(|error| CommandPreviewError::Sewing(Box::new(error)))?;
        }
        change.document().clone_into(&mut garment.drafting);
        let state = DesignGarment::new_with_draft_pieces(garment, rows.map(<[_]>::to_vec))
            .map_err(|e| CommandPreviewError::Candidate(Box::new(e)))?;
        if structure_changed {
            identities
                .check_unused(&state)
                .map_err(|error| CommandPreviewError::DraftIdentityReserve(Box::new(error)))?;
        }
        state
            .validate_current()
            .map_err(|e| CommandPreviewError::Candidate(Box::new(e)))?;
        let report = CommandDraftingPreview {
            design: state.inputs().id(),
            revision: state.inputs().revision().clone(),
            changed,
            structure_changed,
        };
        Ok(PreparedCommand {
            state,
            report: CommandPreview::Drafting(report),
        })
    }
}
