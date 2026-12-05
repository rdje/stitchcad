//! Structural draft publication, snapshot history and exact admission.
use super::*;

fn structure_with_extra_copy(
    original: &sc_core::design::DesignStructure,
    piece_id: EntityId,
    copy_id: EntityId,
) -> sc_core::design::DesignStructure {
    use sc_core::{
        design::{DesignStructure, DesignStructureDefinition},
        ontology::{CopyOrientation, CutCopyDefinition, CutPlan, Mirroring, Piece, PieceInventory},
    };

    let mut pieces = original.pieces().pieces().to_vec();
    let mut definition = pieces.first().expect("piece fixture").definition().clone();
    definition.id = piece_id;
    definition.mirroring = Mirroring::Single;
    definition.quantity = 1;
    let piece = Piece::new(definition, original.topology()).expect("validated additional piece");
    pieces.push(piece);
    let pieces = PieceInventory::new(pieces).expect("complete inventory");
    let mut copies: Vec<_> = original
        .cut_plan()
        .copies()
        .iter()
        .map(|copy| *copy.definition())
        .collect();
    copies.push(CutCopyDefinition {
        id: copy_id,
        piece: piece_id,
        orientation: CopyOrientation::Authored,
    });
    let cut_plan = CutPlan::new(copies, pieces.pieces()).expect("complete copies");
    DesignStructure::new(DesignStructureDefinition {
        id: original.id(),
        revision: original.revision().clone(),
        inputs: original.inputs().clone(),
        pieces,
        cut_plan,
        topology: original.topology().clone(),
    })
    .expect("validated exact proposal")
}

#[test]
fn draft_structure_publication_preserves_inputs_and_moves_through_history() {
    use group_commit::{capacity, group, mutation};
    use sc_core::command::{ChangeDrafting, CommandHistoryDirection, CommandHistoryRequest};

    let owner = notch_preview::owner();
    let original = owner.inputs().structure();
    let design = original.id();
    let revision = original.revision().clone();
    let canonical = original.inputs().clone();
    let prior_pieces = original.pieces().pieces().to_vec();
    let copy_id = id(811002);
    let proposed = structure_with_extra_copy(original, id(811001), copy_id);
    let pieces = proposed.pieces().clone();
    let mut bus = controlled(
        CommandBus::with_edit_history(
            owner,
            Host::new(design),
            vec![],
            capacity(4),
            capacity(4),
            capacity(4),
        )
        .expect("history bus"),
    );
    let source = r#"{"style":"additional_panel"}"#;
    let request = group(
        811003,
        vec![mutation(
            design,
            revision.clone(),
            811003,
            811004,
            MutationPayload::ChangeDrafting(ChangeDrafting::with_structure(
                source.to_owned(),
                vec![],
                proposed,
            )),
        )],
    );
    bus.commit_group(&request)
        .expect("publish the validated structure");
    let current = bus.state().inputs().revision().clone();
    let CommandResult::PieceList(list) = bus
        .execute(&query(design, current.clone(), QueryPayload::GetPieceList))
        .expect("queries the committed pieces");
    assert_eq!(list.pieces(), pieces.pieces());
    assert_eq!(list.draft_source(), Some(source));
    assert_eq!(bus.state().inputs().inputs(), &canonical);
    assert!(bus
        .state()
        .inputs()
        .structure()
        .cut_plan()
        .copy(copy_id)
        .is_some());

    let history = |at, key, direction| {
        CommandHistoryRequest::new(
            CommandMutationContext::new(
                design,
                actor(),
                at,
                CommandIdempotencyKey::from_entity_id(id(key)),
                Some(request.id()),
            ),
            request.clone(),
            direction,
        )
        .expect("bound history")
    };
    bus.apply_history(&history(current, 811005, CommandHistoryDirection::Undo))
        .expect("undo");
    assert_eq!(
        bus.state().inputs().structure().pieces().pieces(),
        prior_pieces
    );
    let at = bus.state().inputs().revision().clone();
    bus.apply_history(&history(at, 811006, CommandHistoryDirection::Redo))
        .expect("redo");
    assert_eq!(bus.state().inputs().structure().pieces(), &pieces);
}

#[test]
fn draft_structure_cannot_consume_a_reserved_copy_identity() {
    use group_commit::{group, mutation};
    use sc_core::command::{ChangeDrafting, CommandIdentityError, CommandPreviewError};

    let owner = notch_preview::owner();
    let design = owner.inputs().id();
    let revision = owner.inputs().revision().clone();
    let copy = id(811012);
    let proposed = structure_with_extra_copy(owner.inputs().structure(), id(811011), copy);
    let mut bus = controlled(
        CommandBus::with_identities(owner.clone(), Host::new(design), vec![copy])
            .expect("currently unused reserved identity"),
    );
    let member = mutation(
        design,
        revision,
        811013,
        811014,
        MutationPayload::ChangeDrafting(ChangeDrafting::with_structure(
            "{}".to_owned(),
            vec![],
            proposed,
        )),
    );
    let error = bus
        .preview(&CommandRequest::Mutation(member.clone()))
        .expect_err("draft cannot own an unused command identity");
    let CommandPreviewError::DraftIdentityReserve(issue) = error else {
        panic!("unexpected preview refusal: {error:?}");
    };
    assert!(matches!(
        *issue,
        CommandIdentityError::AlreadyOwned { identity, index: 0, .. } if identity == copy
    ));
    assert!(bus.commit_group(&group(811013, vec![member])).is_err());
    assert_eq!(bus.state(), &owner);
}

#[test]
fn structural_draft_admission_charges_the_exact_prospective_model_before_copying() {
    use group_commit::{capacity, group, mutation};
    use resource_admission::{control, demand, reset};
    use sc_core::{
        command::{
            ChangeDrafting, CommandControlError, CommandOperationLimitError, CommandOperationLimits,
        },
        design::{
            charge_design_garment_resources, DesignInputs, DesignResourceLimits,
            DesignResourceMeter, DesignSewing,
        },
    };
    use std::num::{NonZeroU64, NonZeroUsize};

    let (owner, _) = resource_copies::owner(Rc::new(Cell::new(0)));
    let original = owner.inputs().structure();
    let structure = structure_with_extra_copy(original, id(811021), id(811022));
    let targets = 1 + structure.pieces().pieces().len() + structure.cut_plan().copies().len();
    let source = r#"{"style":"additional_panel"}"#;
    let mut definition = owner.definition().clone();
    let mut sewing = definition.sewing.definition().clone();
    let mut inputs = sewing.inputs.definition().clone();
    inputs.structure = structure.clone();
    sewing.inputs = DesignInputs::new(inputs).expect("replacement fixture inputs");
    definition.sewing = DesignSewing::new(sewing).expect("replacement fixture sewing");
    source.clone_into(&mut definition.drafting);
    let oracle = DesignGarment::new(definition).expect("independent complete replacement");
    let limits = DesignResourceLimits::new(
        capacity(demand(&oracle).collection_entries() - 1),
        NonZeroUsize::MAX,
        NonZeroU64::MAX,
    );
    let mut meter = DesignResourceMeter::new(limits);
    let expected = charge_design_garment_resources(&oracle, &mut meter)
        .expect_err("the exact replacement exceeds the budget by one entry");
    charge_design_garment_resources(&owner, &mut DesignResourceMeter::new(limits))
        .expect("the original model fits");
    let design = original.id();
    let member = mutation(
        design,
        original.revision().clone(),
        811023,
        811024,
        MutationPayload::ChangeDrafting(ChangeDrafting::with_structure(
            source.to_owned(),
            vec![],
            structure,
        )),
    );
    let target_limit = |maximum| {
        CommandOperationLimits::new(
            NonZeroUsize::MIN,
            capacity(maximum),
            NonZeroUsize::MAX,
            NonZeroUsize::MAX,
        )
    };
    let request = group(811023, vec![member.clone()]);
    assert_eq!(
        target_limit(targets)
            .check_group(&request)
            .expect("exact demand")
            .targets(),
        targets
    );
    assert_eq!(
        target_limit(targets - 1).check_group(&request),
        Err(CommandOperationLimitError::Targets {
            maximum: targets - 1,
            consumed: 0,
            requested: targets,
            index: 0,
            command: CommandId::ChangeDrafting,
        })
    );
    let counters = owner.inputs().sources().host().telemetry();
    let mut bus = CommandBus::with_edit_capacity(owner, Host::new(design), vec![], capacity(1))
        .expect("finite edit bus");
    bus.install_operation_limits(target_limit(targets))
        .expect("exact operation limit");
    bus.install_model_limits(limits)
        .expect("model one entry short");
    bus.install_retained_limits(model_policy())
        .expect("retained policy");
    reset(&counters);
    let error = bus
        .preview(&CommandRequest::Mutation(member))
        .expect_err("oversized prospective model");
    assert_eq!(control(&error), Some(&CommandControlError::Model(expected)));
    let error = bus
        .commit_group(&request)
        .expect_err("atomic oversized draft refusal");
    assert_eq!(control(&error), Some(&CommandControlError::Model(expected)));
    assert_eq!(
        counters[0].get(),
        0,
        "no candidate host copy before either refusal"
    );
}
