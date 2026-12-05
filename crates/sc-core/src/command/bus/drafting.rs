//! Replacing the authored drafting document and its optional structural candidate.
use super::{
    identity::IdentityStage, CommandDifferenceError, CommandPreview, CommandPreviewError,
    PreparationBase, PreparedCommand,
};
use crate::{
    command::{ChangeDrafting, DesignRevision},
    design::{
        DesignGarment, DesignGarmentError, DesignInputs, DesignResourceSource, DesignSewing,
        DraftMaterialBase,
    },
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
    /// Whether the source-owned material catalog or its canonical properties differ.
    pub materials_changed: bool,
}

impl<H: DesignResourceSource + Clone + PartialEq> PreparationBase<'_, H> {
    pub(super) fn prepare_drafting(
        &self,
        change: &ChangeDrafting,
        identities: &IdentityStage<'_>,
    ) -> Result<PreparedCommand<H>, CommandPreviewError<H::Error>> {
        let current = self.state.inputs().structure();
        let material_replacement = change.materials();
        if let Some(structure) = change.structure() {
            if structure.id() != current.id() || structure.revision() != current.revision() {
                return Err(CommandPreviewError::Difference(
                    CommandDifferenceError::StructuralContext,
                ));
            }
            if let Some(replacement) = material_replacement {
                let invalid_bindings = || {
                    CommandPreviewError::Candidate(Box::new(
                        DesignGarmentError::DraftMaterialBindings,
                    ))
                };
                let before = self
                    .state
                    .draft_material_base()
                    .ok_or_else(invalid_bindings)?;
                let after = DraftMaterialBase::checked(
                    structure.inputs(),
                    &replacement.inventory,
                    replacement.count,
                )
                .ok_or_else(invalid_bindings)?;
                if before.materials != after.materials {
                    return Err(CommandPreviewError::Difference(
                        CommandDifferenceError::InputContext,
                    ));
                }
                if before.lengths != after.lengths
                    || before.scalars != after.scalars
                    || current.inputs().logicals() != structure.inputs().logicals()
                {
                    return Err(CommandPreviewError::Difference(
                        CommandDifferenceError::CanonicalInputs,
                    ));
                }
            } else if structure.inputs() != current.inputs() {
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
        let structure_changed = change.structure().is_some_and(|structure| {
            structure.pieces() != current.pieces()
                || structure.cut_plan() != current.cut_plan()
                || structure.topology() != current.topology()
        });
        let materials_changed = material_replacement.is_some_and(|replacement| {
            self.state.inputs().materials() != &replacement.inventory
                || self.state.draft_material_count() != replacement.count
                || change
                    .structure()
                    .is_some_and(|structure| structure.inputs() != current.inputs())
        });
        let changed = changed_source
            || self.state.authored_draft_pieces() != rows
            || structure_changed
            || materials_changed;
        super::operation::admit_draft_replacement(
            self.state,
            self.limits,
            change.document(),
            rows,
            change.structure(),
            material_replacement.map(|replacement| &replacement.inventory),
        )?;
        let mut garment = self.state.definition().clone();
        if let Some(structure) = change.structure() {
            let mut sewing = garment.sewing.into_definition();
            let mut inputs = sewing.inputs.into_definition();
            inputs.structure = structure.clone();
            if let Some(replacement) = material_replacement {
                inputs.materials = replacement.inventory.clone();
            }
            sewing.inputs = DesignInputs::new(inputs)
                .map_err(|error| CommandPreviewError::Inputs(Box::new(error)))?;
            garment.sewing = DesignSewing::new(sewing)
                .map_err(|error| CommandPreviewError::Sewing(Box::new(error)))?;
        }
        change.document().clone_into(&mut garment.drafting);
        let material_count = material_replacement
            .map_or(self.state.draft_material_count(), |replacement| {
                replacement.count
            });
        let state = DesignGarment::new_with_draft(garment, rows.map(<[_]>::to_vec), material_count)
            .map_err(|e| CommandPreviewError::Candidate(Box::new(e)))?;
        if structure_changed || materials_changed {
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
            materials_changed,
        };
        Ok(PreparedCommand {
            state,
            report: CommandPreview::Drafting(report),
        })
    }
}
