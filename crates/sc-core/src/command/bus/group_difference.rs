//! Net actual group differences; per-step reports define the permitted semantic footprint only.
use super::difference::DraftingChange;
use super::{
    difference, CommandDifferenceError, CommandGroupPreviewStep, CommandLengthChange,
    CommandMaterialChange, CommandPreview,
};
use crate::{
    design::{DesignGarment, DesignReferenceHost},
    ontology::{Notch, SewingLandmark},
};
use std::collections::{BTreeMap, BTreeSet};

/// Exact net metadata changes, omitting values restored to their original state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandGroupDifference {
    lengths: Vec<CommandLengthChange>,
    materials: Vec<CommandMaterialChange>,
    notches: Vec<Notch>,
}
impl CommandGroupDifference {
    pub(super) fn resource_parts(
        &self,
    ) -> (&[CommandLengthChange], &[CommandMaterialChange], &[Notch]) {
        let Self {
            lengths,
            materials,
            notches,
        } = self;
        (lengths, materials, notches)
    }
    /// Actual changed dedicated declarations in original canonical inventory order.
    #[must_use]
    pub fn lengths(&self) -> &[CommandLengthChange] {
        &self.lengths
    }
    /// Actual changed assignments in original Piece inventory order.
    #[must_use]
    pub fn materials(&self) -> &[CommandMaterialChange] {
        &self.materials
    }
    /// Actual appended semantic Notches in candidate append order, with tentative identities.
    #[must_use]
    pub fn notches(&self) -> &[Notch] {
        &self.notches
    }
}

pub(super) fn between<H: DesignReferenceHost + PartialEq>(
    before: &DesignGarment<H>,
    after: &DesignGarment<H>,
    steps: &[CommandGroupPreviewStep],
) -> Result<CommandGroupDifference, CommandDifferenceError> {
    let drafting_change = steps
        .iter()
        .filter(|step| step.replay_of().is_none())
        .filter_map(|step| match step.report() {
            CommandPreview::Drafting(report) if report.materials_changed => {
                Some(DraftingChange::Model)
            }
            CommandPreview::Drafting(report) if report.structure_changed => {
                Some(DraftingChange::Structure)
            }
            CommandPreview::Drafting(report) if report.changed => Some(DraftingChange::Source),
            _ => None,
        })
        .max()
        .unwrap_or(DraftingChange::None);
    difference::unchanged_noncanonical_context_at_revision(
        before,
        after,
        before.inputs().revision(),
        drafting_change,
    )?;
    let mut length_ids = BTreeSet::new();
    let mut piece_ids = BTreeSet::new();
    let mut notches = Vec::new();
    for step in steps.iter().filter(|step| step.replay_of().is_none()) {
        match step.report() {
            CommandPreview::Measurement(report) => {
                length_ids.extend(report.changes().iter().map(|c| c.after().id()))
            }
            CommandPreview::Material(report) => {
                piece_ids.extend(report.changes().iter().map(CommandMaterialChange::piece))
            }
            CommandPreview::Notch(report) => notches.push(report.notch().clone()),
            CommandPreview::Drafting(_) => {}
        }
    }
    let original = before.inputs().inputs();
    let candidate = after.inputs().inputs();
    let (original_lengths, candidate_lengths, original_scalars, candidate_scalars) =
        if drafting_change == DraftingChange::Model {
            let before = before
                .draft_material_base()
                .ok_or(CommandDifferenceError::CanonicalInputs)?;
            let after = after
                .draft_material_base()
                .ok_or(CommandDifferenceError::CanonicalInputs)?;
            (before.lengths, after.lengths, before.scalars, after.scalars)
        } else {
            (
                original.lengths(),
                candidate.lengths(),
                original.scalars(),
                candidate.scalars(),
            )
        };
    if original_lengths.len() != candidate_lengths.len()
        || original_scalars != candidate_scalars
        || original.logicals() != candidate.logicals()
    {
        return Err(CommandDifferenceError::CanonicalInputs);
    }
    let mut lengths = Vec::new();
    for (original, candidate) in original_lengths.iter().zip(candidate_lengths) {
        if original.id() != candidate.id() {
            return Err(CommandDifferenceError::CanonicalInputs);
        }
        if original != candidate {
            if !length_ids.contains(&original.id()) {
                return Err(CommandDifferenceError::CanonicalInputs);
            }
            lengths.push(CommandLengthChange {
                before: original.clone(),
                after: candidate.clone(),
            });
        }
    }
    let originals = before.inputs().structure().pieces().pieces();
    let candidates = after.inputs().structure().pieces().pieces();
    let mut materials = Vec::new();
    if drafting_change >= DraftingChange::Structure {
        let candidates: BTreeMap<_, _> =
            candidates.iter().map(|piece| (piece.id(), piece)).collect();
        materials.extend(
            originals
                .iter()
                .filter(|piece| piece_ids.contains(&piece.id()))
                .filter_map(|original| {
                    let candidate = candidates.get(&original.id())?;
                    let before = &original.definition().material;
                    let after = &candidate.definition().material;
                    (before != after).then(|| CommandMaterialChange {
                        piece: original.id(),
                        before: before.clone(),
                        after: after.clone(),
                    })
                }),
        );
    } else {
        if originals.len() != candidates.len() {
            return Err(CommandDifferenceError::Pieces);
        }
        for (original, candidate) in originals.iter().zip(candidates) {
            if original.id() != candidate.id() {
                return Err(CommandDifferenceError::Pieces);
            }
            if original.definition().material != candidate.definition().material {
                if !piece_ids.contains(&original.id()) {
                    return Err(CommandDifferenceError::Pieces);
                }
                materials.push(CommandMaterialChange {
                    piece: original.id(),
                    before: original.definition().material.clone(),
                    after: candidate.definition().material.clone(),
                });
            }
            if original
                .with_material_assignment(candidate.definition().material.clone())
                .as_ref()
                != Ok(candidate)
            {
                return Err(CommandDifferenceError::Pieces);
            }
        }
    }
    let expected: Vec<_> = before
        .sewing()
        .landmarks()
        .iter()
        .cloned()
        .chain(notches.iter().cloned().map(SewingLandmark::Notch))
        .collect();
    if after.sewing().landmarks() != expected {
        return Err(CommandDifferenceError::Landmarks);
    }
    Ok(CommandGroupDifference {
        lengths,
        materials,
        notches,
    })
}
