//! Structural draft publication, snapshot history and exact admission.
use super::*;
use sc_core::{
    design::{DesignStructure, DesignStructureDefinition},
    ontology::MaterialInventory,
};

fn structure_with_extra_copy(
    original: &DesignStructure,
    piece_id: EntityId,
    copy_id: EntityId,
) -> DesignStructure {
    use sc_core::ontology::{
        CopyOrientation, CutCopyDefinition, CutPlan, Mirroring, Piece, PieceInventory,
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

fn draft_material_model(
    owner: &DesignGarment<DesignSources>,
) -> (DesignStructure, MaterialInventory) {
    use sc_core::{
        ontology::{Material, MaterialDefinition},
        value::{
            CanonicalInputTarget, CanonicalInputs, LengthDeclaration, LengthDeclarationDefinition,
            LengthState, ScalarInputDeclaration, ScalarInputDeclarationDefinition, ScalarInputKind,
            ScalarInputState,
        },
    };
    let original = owner.inputs().structure();
    let mut definition = original.definition().clone();
    let catalog = owner.inputs().materials();
    let mut lengths = original.inputs().lengths().to_vec();
    let mut scalars = original.inputs().scalars().to_vec();
    let source = id(811030);
    let width = id(811031);
    lengths.push(
        LengthDeclaration::new(LengthDeclarationDefinition {
            id: width,
            source,
            state: LengthState::Unknown {
                observation: id(811032),
            },
        })
        .expect("draft width observation"),
    );
    let mut boolean = |declaration, observation| {
        let declaration = id(declaration);
        scalars.push(
            ScalarInputDeclaration::new(ScalarInputDeclarationDefinition {
                id: declaration,
                source,
                kind: ScalarInputKind::Boolean,
                state: ScalarInputState::Unknown {
                    observation: id(observation),
                },
            })
            .expect("draft Boolean observation"),
        );
        CanonicalInputTarget::Scalar {
            declaration,
            kind: ScalarInputKind::Boolean,
        }
    };
    let material = MaterialDefinition {
        id: id(811033),
        source,
        name: "Draft linen".into(),
        composition: None,
        width: CanonicalInputTarget::Length(width),
        nap: boolean(811034, 811035),
        directional_print: boolean(811036, 811037),
        striped: boolean(811038, 811039),
        checked: boolean(811040, 811041),
        shrinkage: None,
    };
    definition.inputs =
        CanonicalInputs::with_logicals(lengths, scalars, original.inputs().logicals().clone())
            .expect("disjoint protected and draft inputs");
    let mut materials = catalog.materials().to_vec();
    materials.push(Material::new(material, &definition.inputs).expect("actual draft material"));
    let materials =
        MaterialInventory::new(materials, &definition.inputs).expect("combined catalog");
    (
        DesignStructure::new(definition).expect("complete structure"),
        materials,
    )
}

#[test]
fn draft_materials_publish_and_withdraw_only_their_own_properties() {
    use group_commit::{capacity, group, mutation};
    use sc_core::command::ChangeDrafting;

    let owner = notch_preview::owner();
    let design = owner.inputs().id();
    let original = owner.inputs().inputs().clone();
    let original_catalog = owner.inputs().materials().clone();
    let (structure, catalog) = draft_material_model(&owner);
    let mut bus = controlled(
        CommandBus::with_edit_capacity(owner, Host::new(design), vec![], capacity(2))
            .expect("two atomic draft edits"),
    );
    let request = |group_id, key, structure: DesignStructure, materials, count| {
        let revision = structure.revision().clone();
        group(
            group_id,
            vec![mutation(
                design,
                revision,
                group_id,
                key,
                MutationPayload::ChangeDrafting(ChangeDrafting::with_materials(
                    "{}".to_owned(),
                    vec![],
                    structure,
                    materials,
                    count,
                )),
            )],
        )
    };
    bus.commit_group(&request(811042, 811043, structure, catalog.clone(), 1))
        .expect("publish one draft material and its own declarations");
    assert_eq!(bus.state().inputs().materials(), &catalog);
    assert_eq!(bus.state().draft_material_count(), 1);
    assert!(bus.state().inputs().inputs().length(id(811031)).is_some());

    let mut removed = bus.state().inputs().structure().definition().clone();
    removed.inputs = original.clone();
    bus.commit_group(&request(
        811044,
        811045,
        DesignStructure::new(removed).expect("withdraw draft properties"),
        original_catalog.clone(),
        0,
    ))
    .expect("withdraw the draft-owned material and declarations");
    assert_eq!(bus.state().inputs().materials(), &original_catalog);
    assert_eq!(bus.state().inputs().inputs(), &original);
    assert_eq!(bus.state().draft_material_count(), 0);
}

#[test]
fn draft_materials_cannot_rewrite_a_bound_measurement() {
    use group_commit::{capacity, group, mutation};
    use sc_core::{
        command::{
            ChangeDrafting, CommandDifferenceError, CommandGroupCommitError,
            CommandGroupPreviewError, CommandPreviewError,
        },
        value::{LengthDeclaration, LengthState},
    };

    let owner = notch_preview::owner();
    let design = owner.inputs().id();
    let (structure, catalog) = draft_material_model(&owner);
    let mut definition = structure.definition().clone();
    let mut measurement = measurement_preview::original(&owner).definition().clone();
    measurement.state = LengthState::Unknown {
        observation: id(811046),
    };
    definition.inputs = definition
        .inputs
        .with_length_declaration(LengthDeclaration::new(measurement).expect("changed Measurement"))
        .expect("specific existing declaration");
    let revision = definition.revision.clone();
    let proposal = ChangeDrafting::with_materials(
        "{}".to_owned(),
        vec![],
        DesignStructure::new(definition).expect("composed candidate"),
        catalog,
        1,
    );
    let mut bus = controlled(
        CommandBus::with_edit_capacity(owner.clone(), Host::new(design), vec![], capacity(1))
            .expect("one atomic draft edit"),
    );
    let member = mutation(
        design,
        revision,
        811047,
        811048,
        MutationPayload::ChangeDrafting(proposal),
    );
    assert!(matches!(
        bus.preview(&CommandRequest::Mutation(member.clone())),
        Err(CommandPreviewError::Difference(
            CommandDifferenceError::CanonicalInputs
        ))
    ));
    assert!(matches!(
        bus.commit_group(&group(811047, vec![member])),
        Err(CommandGroupCommitError::Preparation(error))
            if matches!(error.as_ref(), CommandGroupPreviewError::Mutation { issue, .. }
                if matches!(issue.as_ref(), CommandPreviewError::Difference(CommandDifferenceError::CanonicalInputs)))
    ));
    assert_eq!(bus.state(), &owner);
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
    let structure = bus.state().inputs().structure();
    assert!(std::ptr::eq(
        list.cut_copies(),
        structure.cut_plan().copies()
    ));
    assert!(std::ptr::eq(
        list.materials(),
        bus.state().inputs().materials().materials()
    ));
    assert_eq!(
        list.topology_registration_count(),
        structure.topology().registration_count()
    );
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
    use group_commit::{capacity, group, mutation};
    use sc_core::command::{
        ChangeDrafting, CommandGroupCommitError, CommandGroupPreviewError, CommandIdentityError,
        CommandPreviewError,
    };

    let owner = notch_preview::owner();
    let design = owner.inputs().id();
    let revision = owner.inputs().revision().clone();
    let copy = id(811012);
    let proposed = structure_with_extra_copy(owner.inputs().structure(), id(811011), copy);
    let mut bus = controlled(
        CommandBus::with_edit_capacity(owner.clone(), Host::new(design), vec![copy], capacity(1))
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
    assert!(matches!(
        error,
        CommandPreviewError::DraftIdentityReserve(issue)
            if matches!(
                *issue,
                CommandIdentityError::AlreadyOwned { identity, index: 0, .. } if identity == copy
            )
    ));
    assert!(matches!(
        bus.commit_group(&group(811013, vec![member])),
        Err(CommandGroupCommitError::Preparation(error))
            if matches!(error.as_ref(), CommandGroupPreviewError::Mutation { issue, .. }
                if matches!(issue.as_ref(), CommandPreviewError::DraftIdentityReserve(_)))
    ));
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
