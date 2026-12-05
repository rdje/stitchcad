//! Exact actual candidate differences, with closed coverage of every implemented owner definition.
use super::{CommandLengthChange, CommandMaterialChange};
use crate::{
    command::{AddNotch, AssignMaterial, ChangeMeasurement, DesignRevision},
    design::{
        DesignGarment, DesignGarmentDefinition, DesignInputsDefinition, DesignReferenceHost,
        DesignSewingDefinition, DesignStructureDefinition,
    },
    ontology::{EntityId, Notch, Piece, SewingLandmark},
    value::CanonicalInputs,
};
use core::fmt;

/// A private candidate changed content outside its implemented semantic operation.
/// This is an implementation-integrity refusal, never a partially applied command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandDifferenceError {
    /// Original garment metadata families differ.
    GarmentContext,
    /// Original sewing graph differs.
    SewingGraph,
    /// Original canonical recipe, registry, higher sources or references differ.
    InputContext,
    /// Original Design identity/revision, canonical values, cut plan or ledger differs.
    StructuralContext,
    /// Canonical ownership/order or an unselected canonical declaration differs.
    CanonicalInputs,
    /// Actual selected dedicated declaration differs from explicit replacement intent.
    LengthIntent {
        /// Original bound canonical declaration identity.
        declaration: EntityId,
    },
    /// Original Piece count, identity order or an unpermitted Piece field differs.
    Pieces,
    /// Original semantic landmark order/content or append-only Notch shape differs.
    Landmarks,
    /// Actual selected Material assignment differs from explicit intent.
    MaterialIntent {
        /// Actual selected Piece identity.
        piece: EntityId,
    },
    /// Actual appended Notch differs from its intended owner/anchor/bindings/staged identity.
    NotchIntent,
}
impl fmt::Display for CommandDifferenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "private candidate difference refused: {self:?}")
    }
}
impl std::error::Error for CommandDifferenceError {}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum DraftingChange {
    None,
    Source,
    Structure,
    Model,
}

// Each pair of exhaustive patterns deliberately has no `..`: adding any owned definition field
// requires an explicit comparison decision here. Only Pieces/landmarks are compared separately.
pub(super) fn unchanged_context<H: DesignReferenceHost + PartialEq>(
    before: &DesignGarment<H>,
    after: &DesignGarment<H>,
) -> Result<(), CommandDifferenceError> {
    unchanged_noncanonical_context(before, after)?;
    if before.inputs().inputs() != after.inputs().inputs() {
        return Err(CommandDifferenceError::StructuralContext);
    }
    Ok(())
}

pub(super) fn unchanged_noncanonical_context<H: DesignReferenceHost + PartialEq>(
    before: &DesignGarment<H>,
    after: &DesignGarment<H>,
) -> Result<(), CommandDifferenceError> {
    unchanged_noncanonical_context_at_revision(
        before,
        after,
        before.inputs().revision(),
        DraftingChange::None,
    )
}

pub(super) fn unchanged_noncanonical_context_at_revision<H: DesignReferenceHost + PartialEq>(
    before: &DesignGarment<H>,
    after: &DesignGarment<H>,
    expected_revision: &DesignRevision,
    drafting_change: DraftingChange,
) -> Result<(), CommandDifferenceError> {
    let DesignGarmentDefinition {
        sewing: _,
        pockets,
        notions,
        closures,
        layers,
        hems,
        constructions,
        drafting: original_drafting,
    } = before.definition();
    let original = (pockets, notions, closures, layers, hems, constructions);
    let DesignGarmentDefinition {
        sewing: _,
        pockets,
        notions,
        closures,
        layers,
        hems,
        constructions,
        drafting,
    } = after.definition();
    if original != (pockets, notions, closures, layers, hems, constructions)
        || (drafting_change == DraftingChange::None
            && (original_drafting != drafting
                || before.authored_draft_pieces() != after.authored_draft_pieces()))
    {
        return Err(CommandDifferenceError::GarmentContext);
    }
    let DesignSewingDefinition {
        inputs: _,
        graph,
        landmarks: _,
    } = before.sewing().definition();
    let original = graph;
    let DesignSewingDefinition {
        inputs: _,
        graph,
        landmarks: _,
    } = after.sewing().definition();
    if original != graph {
        return Err(CommandDifferenceError::SewingGraph);
    }
    let DesignInputsDefinition {
        structure: _,
        parameters,
        recipe,
        formula_sources,
        semantic_recipe,
        materials: original_materials,
        sources,
        references,
    } = before.inputs().definition();
    let original = (
        parameters,
        recipe,
        formula_sources,
        semantic_recipe,
        sources,
        references,
    );
    let DesignInputsDefinition {
        structure: _,
        parameters,
        recipe,
        formula_sources,
        semantic_recipe,
        materials,
        sources,
        references,
    } = after.inputs().definition();
    if original
        != (
            parameters,
            recipe,
            formula_sources,
            semantic_recipe,
            sources,
            references,
        )
    {
        return Err(CommandDifferenceError::InputContext);
    }
    if drafting_change == DraftingChange::Model {
        let before = before
            .draft_material_base()
            .ok_or(CommandDifferenceError::InputContext)?;
        let after = after
            .draft_material_base()
            .ok_or(CommandDifferenceError::InputContext)?;
        if before.materials != after.materials {
            return Err(CommandDifferenceError::InputContext);
        }
    } else if original_materials != materials
        || before.draft_material_count() != after.draft_material_count()
    {
        return Err(CommandDifferenceError::InputContext);
    }
    let DesignStructureDefinition {
        id,
        revision: _,
        inputs: _,
        pieces: _,
        cut_plan,
        topology,
    } = before.inputs().structure().definition();
    let (original_id, original_plan, original_topology) = (id, cut_plan, topology);
    let DesignStructureDefinition {
        id,
        revision,
        inputs: _,
        pieces: _,
        cut_plan,
        topology,
    } = after.inputs().structure().definition();
    if original_id != id
        || revision != expected_revision
        || (drafting_change < DraftingChange::Structure
            && (original_plan != cut_plan || original_topology != topology))
    {
        return Err(CommandDifferenceError::StructuralContext);
    }
    Ok(())
}

pub(super) fn length_changes(
    before: &CanonicalInputs,
    after: &CanonicalInputs,
    intent: &ChangeMeasurement,
) -> Result<Vec<CommandLengthChange>, CommandDifferenceError> {
    let identity = intent.replacement().id();
    let original = before
        .length(identity)
        .ok_or(CommandDifferenceError::CanonicalInputs)?;
    let candidate = after
        .length(identity)
        .ok_or(CommandDifferenceError::CanonicalInputs)?;
    if candidate != intent.replacement() {
        return Err(CommandDifferenceError::LengthIntent {
            declaration: identity,
        });
    }
    if after.with_length_declaration(original.clone()).as_ref() != Ok(before) {
        return Err(CommandDifferenceError::CanonicalInputs);
    }
    Ok(if original == candidate {
        vec![]
    } else {
        vec![CommandLengthChange {
            before: original.clone(),
            after: candidate.clone(),
        }]
    })
}

pub(super) fn material_changes(
    before: &[Piece],
    after: &[Piece],
    intent: &AssignMaterial,
) -> Result<Vec<CommandMaterialChange>, CommandDifferenceError> {
    if before.len() != after.len() {
        return Err(CommandDifferenceError::Pieces);
    }
    for (original, candidate) in before.iter().zip(after) {
        if original.id() != candidate.id() {
            return Err(CommandDifferenceError::Pieces);
        }
        if intent.pieces().pieces().contains(&original.id()) {
            if &candidate.definition().material != intent.material() {
                return Err(CommandDifferenceError::MaterialIntent {
                    piece: original.id(),
                });
            }
            // Compare complete held Piece value, allowing exactly the actual assignment field.
            if original
                .with_material_assignment(candidate.definition().material.clone())
                .as_ref()
                != Ok(candidate)
            {
                return Err(CommandDifferenceError::Pieces);
            }
        } else if original != candidate {
            return Err(CommandDifferenceError::Pieces);
        }
    }
    let mut changes = Vec::new();
    for identity in intent.pieces().pieces() {
        let original = before
            .iter()
            .find(|piece| piece.id() == *identity)
            .ok_or(CommandDifferenceError::Pieces)?;
        let candidate = after
            .iter()
            .find(|piece| piece.id() == *identity)
            .ok_or(CommandDifferenceError::Pieces)?;
        if original.definition().material != candidate.definition().material {
            changes.push(CommandMaterialChange {
                piece: *identity,
                before: original.definition().material.clone(),
                after: candidate.definition().material.clone(),
            });
        }
    }
    Ok(changes)
}

pub(super) fn added_notch(
    before: &[SewingLandmark],
    after: &[SewingLandmark],
    intent: AddNotch,
    identity: EntityId,
) -> Result<Notch, CommandDifferenceError> {
    let Some((SewingLandmark::Notch(notch), prefix)) = after.split_last() else {
        return Err(CommandDifferenceError::Landmarks);
    };
    if prefix != before {
        return Err(CommandDifferenceError::Landmarks);
    }
    if notch.piece() != intent.piece() || notch.definition() != &intent.definition_with_id(identity)
    {
        return Err(CommandDifferenceError::NotchIntent);
    }
    Ok(notch.clone())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use crate::value::{LengthDeclaration, LengthDeclarationDefinition, LengthState};

    fn canonical_length(identity: u128, source: u128) -> LengthDeclaration {
        LengthDeclaration::new(LengthDeclarationDefinition {
            id: EntityId::from_bits(identity),
            source: EntityId::from_bits(source),
            state: LengthState::Unknown {
                observation: EntityId::from_bits(899),
            },
        })
        .expect("actual dedicated canonical declaration")
    }

    #[test]
    fn actual_length_diff_checks_selected_intent_and_every_unselected_canonical_record() {
        let before = CanonicalInputs::new(
            vec![canonical_length(800, 810), canonical_length(801, 811)],
            vec![],
        )
        .expect("actual canonical owner");
        let replacement = canonical_length(800, 820);
        let intent = ChangeMeasurement::new(EntityId::from_bits(850), replacement.clone());
        assert_eq!(
            length_changes(&before, &before, &intent),
            Err(CommandDifferenceError::LengthIntent {
                declaration: replacement.id()
            })
        );
        let after = before
            .with_length_declaration(replacement.clone())
            .expect("stable actual replacement");
        let changes = length_changes(&before, &after, &intent).expect("actual selected change");
        assert_eq!(changes.len(), 1);
        assert_eq!(
            changes.first().expect("actual change").before(),
            before.length(replacement.id()).expect("actual original")
        );
        assert_eq!(
            changes.first().expect("actual change").after(),
            &replacement
        );
        let unrelated = after
            .with_length_declaration(canonical_length(801, 821))
            .expect("valid unselected declaration change");
        assert_eq!(
            length_changes(&before, &unrelated, &intent),
            Err(CommandDifferenceError::CanonicalInputs)
        );
    }

    #[test]
    fn actual_length_diff_omits_exact_noop_and_refuses_inventory_or_order_drift() {
        let first = canonical_length(800, 810);
        let second = canonical_length(801, 811);
        let before = CanonicalInputs::new(vec![first.clone(), second.clone()], vec![])
            .expect("actual owner");
        let intent = ChangeMeasurement::new(EntityId::from_bits(850), first.clone());
        assert!(length_changes(&before, &before, &intent)
            .expect("exact no-op")
            .is_empty());
        let reordered = CanonicalInputs::new(vec![second, first], vec![])
            .expect("independently valid reordered owner");
        assert_eq!(
            length_changes(&before, &reordered, &intent),
            Err(CommandDifferenceError::CanonicalInputs)
        );
        let empty = CanonicalInputs::new(vec![], vec![]).expect("valid empty draft");
        assert_eq!(
            length_changes(&before, &empty, &intent),
            Err(CommandDifferenceError::CanonicalInputs)
        );
    }
    use crate::{
        command::PieceSelection,
        ontology::{
            CuttingSide, DeterministicIdGenerator, DirectedEdge, Direction, EdgeAnchor,
            IdentityLedger, LabelText, MaterialAssignment, Mirroring, NotchDimensionBindings,
            NotchProfileBindings, Param, PieceDefinition, ProfileParameterRef,
        },
    };

    fn fixture() -> (Vec<Piece>, IdentityLedger) {
        let mut ledger = IdentityLedger::new();
        let edges = ledger
            .declare_edges(&mut DeterministicIdGenerator::new(), 2)
            .expect("actual declared topology");
        let pieces = edges
            .into_iter()
            .enumerate()
            .map(|(index, edge)| {
                Piece::new(
                    PieceDefinition {
                        id: EntityId::from_bits(100 + index as u128),
                        boundary: vec![DirectedEdge {
                            edge,
                            direction: Direction::Original,
                        }],
                        holes: vec![],
                        construction_lines: vec![],
                        quantity: 1,
                        mirroring: Mirroring::Single,
                        cut_on_fold: false,
                        fold_edges: vec![],
                        cutting_side: CuttingSide::Face,
                        material: MaterialAssignment::Unresolved("original exact intent".into()),
                        layer_index: 0,
                        label: LabelText {
                            name: "actual Piece".into(),
                            size: "M".into(),
                            fabric: "printed text".into(),
                            colorway: "original".into(),
                        },
                    },
                    &ledger,
                )
                .expect("actual valid immutable Piece")
            })
            .collect();
        (pieces, ledger)
    }
    fn assignment(piece: EntityId, material: MaterialAssignment) -> AssignMaterial {
        AssignMaterial::new(
            PieceSelection::new(vec![piece]).expect("actual selection"),
            material,
        )
        .expect("nonblank actual intent")
    }

    #[test]
    fn actual_material_diff_rejects_unrelated_piece_fields_order_and_unselected_changes() {
        let (before, ledger) = fixture();
        let first = before.first().expect("actual first Piece");
        let intent = assignment(
            first.id(),
            MaterialAssignment::Assigned(EntityId::from_bits(500)),
        );
        let mut after = before.clone();
        *after.first_mut().expect("candidate target") = first
            .with_material_assignment(intent.material().clone())
            .expect("exact replacement");
        let changes =
            material_changes(&before, &after, &intent).expect("actual changed assignment");
        assert_eq!(changes.len(), 1);
        assert_eq!(
            changes.first().expect("actual change").before(),
            &first.definition().material
        );
        assert_eq!(
            changes.first().expect("actual change").after(),
            intent.material()
        );
        let mut changed_label = after.clone();
        let mut definition = changed_label
            .first()
            .expect("actual changed Piece")
            .definition()
            .clone();
        definition.label.fabric.push_str(" unintended");
        *changed_label.first_mut().expect("actual target") =
            Piece::new(definition, &ledger).expect("valid unrelated label mutation");
        assert_eq!(
            material_changes(&before, &changed_label, &intent),
            Err(CommandDifferenceError::Pieces)
        );
        let mut reversed = after.clone();
        reversed.reverse();
        assert_eq!(
            material_changes(&before, &reversed, &intent),
            Err(CommandDifferenceError::Pieces)
        );
        let last = after.last_mut().expect("unselected Piece");
        *last = last
            .with_material_assignment(intent.material().clone())
            .expect("valid unselected mutation");
        assert_eq!(
            material_changes(&before, &after, &intent),
            Err(CommandDifferenceError::Pieces)
        );
    }

    #[test]
    fn actual_material_diff_omits_noops_and_refuses_mismatched_requested_assignment() {
        let (before, _) = fixture();
        let first = before.first().expect("actual target");
        let noop = assignment(first.id(), first.definition().material.clone());
        assert!(material_changes(&before, &before, &noop)
            .expect("exact noop")
            .is_empty());
        let intent = assignment(
            first.id(),
            MaterialAssignment::Unresolved("  new reason\n".into()),
        );
        assert_eq!(
            material_changes(&before, &before, &intent),
            Err(CommandDifferenceError::MaterialIntent { piece: first.id() })
        );
        let mut after = before.clone();
        *after.first_mut().expect("candidate target") = first
            .with_material_assignment(intent.material().clone())
            .expect("exact reason replacement");
        assert_eq!(
            material_changes(&before, &after, &intent)
                .expect("actual reason change")
                .first()
                .expect("one exact change")
                .after(),
            intent.material()
        );
    }

    #[test]
    fn actual_notch_diff_checks_original_prefix_and_exact_appended_identity_and_bindings() {
        let (pieces, ledger) = fixture();
        let piece = pieces.first().expect("actual owner");
        let reference = ProfileParameterRef::new(EntityId::from_bits(600));
        let bindings = NotchProfileBindings {
            style: reference,
            sample: NotchDimensionBindings {
                depth: reference,
                width: reference,
            },
            production: NotchDimensionBindings {
                depth: reference,
                width: reference,
            },
            encoding: reference,
        };
        let intent = AddNotch::new(
            piece.id(),
            EdgeAnchor {
                edge: piece.edges().next().expect("actual edge").edge,
                param: Param::START,
            },
            bindings,
        );
        let original = Notch::new(
            intent.definition_with_id(EntityId::from_bits(700)),
            piece,
            &ledger,
        )
        .expect("original actual landmark");
        let identity = EntityId::from_bits(701);
        let added = Notch::new(intent.definition_with_id(identity), piece, &ledger)
            .expect("actual appended landmark");
        let before = vec![SewingLandmark::Notch(original.clone())];
        let after = vec![
            SewingLandmark::Notch(original),
            SewingLandmark::Notch(added.clone()),
        ];
        assert_eq!(added_notch(&before, &after, intent, identity), Ok(added));
        assert_eq!(
            added_notch(&before, &after, intent, EntityId::from_bits(702)),
            Err(CommandDifferenceError::NotchIntent)
        );
        let mut reversed = after;
        reversed.reverse();
        assert_eq!(
            added_notch(&before, &reversed, intent, identity),
            Err(CommandDifferenceError::Landmarks)
        );
    }
}
