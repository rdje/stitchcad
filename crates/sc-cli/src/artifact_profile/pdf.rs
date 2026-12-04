use super::composition::NOTCH_FIELD;
use super::cut::{select_cut_notches, CutContour, ProfileAllowance, ALLOWANCE_FIELD};
use super::logical_notches::{prepare_logical_notches, requested_notch_context, LogicalNotches};
use super::{
    concrete_value, factory_format_record, field_decision, format_record, format_refusal,
    notch_count, require_profile_pin, required_field, scalar_candidate_fields, unresolved_record,
    DraftGeometry, DraftShrinkage, DxfFieldDecision,
};
use sc_artifacts::{
    write_pdf_preview, write_pdf_preview_with_logical_notches, write_pdf_with_construction,
    Flattening, MarkKind, NotchGeometry, PageLayout, Pattern, PdfArtifact, PdfConstruction,
    PdfError, PdfPreviewContour, PdfPreviewOptions, PDF_TARGET,
};
use sc_constraints::{Limits, Origin, Outcome, Solution};
use sc_core::command::{ArtifactDisposition, ArtifactImpact, ArtifactStage};
use sc_core::ontology::SelectedProfilePin;
use sc_profiles::{CandidateOutcome, Kind, NotchContext, Profile, Refusal, State};
use sc_store::Value;
use std::collections::BTreeMap;

const UNITS: &str = "units";

pub(super) fn format_decision(
    profile: &Profile,
    stage: ArtifactStage,
) -> Result<DxfFieldDecision<'_>, Refusal> {
    let parameter = required_field(profile, UNITS, Kind::Enum)?;
    Ok(field_decision(
        parameter,
        stage,
        Some(ArtifactImpact::Units),
    ))
}

pub(crate) fn write_profile_pdf(
    pin: &SelectedProfilePin,
    profile: &Profile,
    pattern: &Pattern,
    layout: PageLayout,
    notch_context: Option<&Value>,
    stage: ArtifactStage,
    construction: PdfConstruction<'_>,
) -> Result<PdfArtifact, Refusal> {
    require_profile_pin(pin, profile, PDF_TARGET)?;
    let mut decision = format_decision(profile, stage)?;
    if decision.parameter.state == State::Unknown {
        return Err(format_refusal(
            &decision,
            "release_unknown_blocking",
            "ask a person to record the drawing units",
        ));
    }

    let allowance = if pattern.pieces.is_empty() {
        ProfileAllowance::Undeclared
    } else {
        ProfileAllowance::bind(profile, stage)?
    };
    let mut roots = vec![UNITS];
    if matches!(allowance, ProfileAllowance::Declared(_)) {
        roots.push(ALLOWANCE_FIELD);
    }
    let solution = select_preview_values(profile, &roots)?;
    let units = concrete_value(&mut decision, Some(&solution))?;
    let (contour, selected_allowance) = allowance.select(&solution)?;
    let scale_square = match units.as_text() {
        Some("mm") => "scale square: 100 mm on each side",
        Some("cm") => "scale square: 10 cm on each side",
        _ => {
            return Err(format_refusal(
                &decision,
                "profile_token_unknown",
                "choose mm or cm for the scale legend",
            ))
        }
    };
    let mut notice = "UNAPPROVED FACTORY PROFILE PREVIEW".to_owned();
    if solution
        .selections
        .iter()
        .any(|entry| entry.origin == Origin::Assumed)
    {
        notice.push_str(" - ASSUMED PROFILE VALUES");
    }
    if solution.selections.iter().any(|entry| {
        matches!(
            entry.origin,
            Origin::PreferenceHeld | Origin::PreferenceOverridden(_)
        )
    }) || decision.policy.preference_badge()
    {
        notice.push_str(" - PROFILE PREFERENCE");
    }
    let writer_contour = match contour {
        CutContour::WithAllowance => PdfPreviewContour::WithAllowance,
        CutContour::Net => {
            notice.push_str(" - ADD ALLOWANCE DOWNSTREAM");
            PdfPreviewContour::Net
        }
        CutContour::Omitted => {
            notice.push_str(" - CUT CONTOUR OPEN");
            PdfPreviewContour::SewOnly
        }
    };
    let mut fields = BTreeMap::from([(UNITS.to_owned(), format_record(&decision, units))]);
    if let Some((field, value)) = selected_allowance {
        fields.insert(ALLOWANCE_FIELD.to_owned(), format_record(&field, value));
    }
    let mut unresolved = Vec::new();
    if let ProfileAllowance::Open(field, resolve) = allowance {
        unresolved.push(unresolved_record(
            &field,
            resolve,
            "cut_boundary_and_notch_strokes_omitted",
            pattern
                .pieces
                .iter()
                .map(|piece| (piece, Some(notch_count(piece))))
                .collect(),
        ));
    }
    let (authored, logical) = if contour == CutContour::WithAllowance {
        let (context, operation) = if stage == ArtifactStage::Production {
            (Some(NotchContext::Production), "PDF production check")
        } else {
            (requested_notch_context(notch_context), "PDF preview")
        };
        (
            select_cut_notches(profile, pattern, stage, operation)?,
            prepare_logical_notches(pattern, context, |bindings, context| {
                profile.notch_artifact_scope(bindings, context, stage)
            })?,
        )
    } else {
        (DraftGeometry::Authored, None)
    };
    let mut assumed_notch = logical.as_ref().is_some_and(|notches| notches.assumed);
    let mut preferred_notch = logical.as_ref().is_some_and(|notches| notches.preferred);
    let notch_geometry = match authored {
        DraftGeometry::Authored => NotchGeometry::Authored,
        DraftGeometry::Open(record) => {
            unresolved.push(record);
            NotchGeometry::Open
        }
        DraftGeometry::Resolved {
            policy,
            field,
            value,
        } => {
            assumed_notch |= field.policy.disposition() == ArtifactDisposition::Badge;
            preferred_notch |= field.policy.preference_badge();
            fields.insert(NOTCH_FIELD.to_owned(), format_record(&field, value));
            policy
        }
    };
    if notch_geometry == NotchGeometry::Open
        || logical.as_ref().is_some_and(LogicalNotches::has_omissions)
    {
        notice.push_str(" - UNRESOLVED NOTCHES OMITTED");
    }
    if assumed_notch {
        notice.push_str(" - ASSUMED NOTCH GEOMETRY");
    }
    if preferred_notch {
        notice.push_str(" - PREFERRED NOTCH GEOMETRY");
    }
    let shrinkage = if pattern.pieces.is_empty() {
        DraftShrinkage::Undeclared
    } else {
        DraftShrinkage::bind(profile, stage)?
    };
    let mut compensated_folds = BTreeMap::new();
    let mut compensated_zippers = Vec::new();
    let mut compensated_hooks_and_bars = Vec::new();
    let mut compensated_buttons = Vec::new();
    let compensated = match shrinkage {
        DraftShrinkage::Undeclared => None,
        DraftShrinkage::Open(field, resolve) => {
            notice.push_str("\nUNCOMPENSATED MATERIAL SHRINKAGE");
            unresolved.push(unresolved_record(
                &field,
                resolve,
                "shrinkage_compensation_omitted",
                pattern.pieces.iter().map(|piece| (piece, None)).collect(),
            ));
            None
        }
        DraftShrinkage::Resolved(field, value, scale) => {
            let material_notice = if field.policy.disposition() == ArtifactDisposition::Badge {
                "\nASSUMED SHRINKAGE COMPENSATION"
            } else if field.policy.preference_badge() {
                "\nPREFERRED SHRINKAGE COMPENSATION"
            } else {
                "\nMATERIAL SHRINKAGE COMPENSATED"
            };
            notice.push_str(material_notice);
            fields.insert(
                field.parameter.name.clone(),
                format_record(&field, value.to_value()),
            );
            if scale.is_identity() {
                None
            } else {
                for (name, line) in construction.folds {
                    let line = scale.line(*line).ok_or_else(|| {
                        refusal(
                            "cut_instructions",
                            format!("the compensated fold of {name} is out of range"),
                        )
                    })?;
                    compensated_folds.insert(name.clone(), line);
                }
                for zipper in construction.zippers {
                    let mut moved = zipper.clone();
                    for side in &mut moved.sides {
                        side.opening = scale.line(side.opening).ok_or_else(|| {
                            refusal(
                                "release_fasteners",
                                format!("the compensated zipper {} is out of range", zipper.name),
                            )
                        })?;
                    }
                    compensated_zippers.push(moved);
                }
                for hardware in construction.hooks_and_bars {
                    let mut moved = hardware.clone();
                    for anchor in [&mut moved.hook, &mut moved.bar] {
                        anchor.direction = scale.line(anchor.direction).ok_or_else(|| {
                            refusal(
                                "release_fasteners",
                                format!(
                                    "the compensated hook and bar {} is out of range",
                                    hardware.name
                                ),
                            )
                        })?;
                    }
                    compensated_hooks_and_bars.push(moved);
                }
                for button in construction.buttons {
                    let mut moved = button.clone();
                    for point in [
                        &mut moved.button_at,
                        &mut moved.hole_from,
                        &mut moved.hole_to,
                    ] {
                        *point = scale.point(*point).ok_or_else(|| {
                            refusal(
                                "buttons",
                                format!(
                                    "the compensated button pair {} is out of range",
                                    button.name
                                ),
                            )
                        })?;
                    }
                    compensated_buttons.push(moved);
                }
                let flattening = Flattening {
                    bound: 100,
                    achieved: crate::draft::TOLERANCE + 1,
                };
                Some(
                    scale
                        .drawing(
                            pattern,
                            flattening,
                            contour == CutContour::WithAllowance,
                            |kind| match kind {
                                MarkKind::ProfileNotch(bindings) => logical
                                    .as_ref()
                                    .is_some_and(|notches| notches.draws(bindings)),
                                _ => notch_geometry != NotchGeometry::Open,
                            },
                        )?
                        .0,
                )
            }
        }
    };
    let options = PdfPreviewOptions {
        contour: writer_contour,
        notch_geometry,
        scale_square,
        notice: &notice,
    };
    let drawing = compensated.as_ref().unwrap_or(pattern);
    let construction = if compensated.is_some() {
        PdfConstruction {
            folds: &compensated_folds,
            zippers: &compensated_zippers,
            hooks_and_bars: &compensated_hooks_and_bars,
            buttons: &compensated_buttons,
            cut_labels: construction.cut_labels,
        }
    } else {
        construction
    };
    let output = if contour == CutContour::WithAllowance
        && !(construction.folds.is_empty()
            && construction.zippers.is_empty()
            && construction.hooks_and_bars.is_empty()
            && construction.buttons.is_empty()
            && construction.cut_labels.is_empty())
    {
        write_pdf_with_construction(
            drawing,
            layout,
            options,
            logical.as_ref().map(|notches| &notches.geometry),
            construction,
        )
    } else if let Some(notches) = &logical {
        write_pdf_preview_with_logical_notches(drawing, layout, options, &notches.geometry)
    } else {
        write_pdf_preview(drawing, layout, options)
    };
    let mut artifact = output.map_err(|error| {
        let field = match error {
            PdfError::InvalidNotch { .. } => "parameters[notch_geometry]",
            PdfError::InvalidLogicalNotch { .. } => "notch",
            PdfError::InvalidFold { .. } | PdfError::InvalidCutLabel { .. } => "cut_instructions",
            PdfError::InvalidZipper { .. } | PdfError::InvalidHookAndBar { .. } => {
                "release_fasteners"
            }
            PdfError::InvalidButton { .. } => "buttons",
            _ => "drawing",
        };
        refusal(field, error.to_string())
    })?;
    let Value::Object(mut record) =
        sc_store::parse(&artifact.record).map_err(|error| refusal("record", error.to_string()))?
    else {
        return Err(refusal(
            "record",
            "the PDF record must be an object".to_owned(),
        ));
    };
    if !unresolved.is_empty() {
        record.insert(
            "factory_unresolved_fields".to_owned(),
            Value::List(unresolved),
        );
    }
    if let Some(notches) = logical {
        record.insert("factory_logical_notches".to_owned(), notches.record);
    }
    if !matches!(allowance, ProfileAllowance::Undeclared) {
        record.insert("seam_allowance".to_owned(), contour.allowance_record());
    }
    if contour == CutContour::Net {
        record.insert(
            "losses".to_owned(),
            Value::List(vec![Value::Text(
                "cut_boundary_and_cut_notch_strokes_omitted_for_downstream_allowance".to_owned(),
            )]),
        );
    }
    record.insert(
        "factory_candidate_fields".to_owned(),
        Value::Object(scalar_candidate_fields(profile, &solution, |name| {
            fields.contains_key(name)
        })),
    );
    record.insert(
        "factory_format".to_owned(),
        factory_format_record(profile, fields),
    );
    record.insert(
        "scale_square_label".to_owned(),
        Value::Text(scale_square.to_owned()),
    );
    record.insert("preview_notice".to_owned(), Value::Text(notice));
    artifact.record = Value::Object(record).to_text();
    Ok(artifact)
}

fn select_preview_values(profile: &Profile, roots: &[&str]) -> Result<Solution, Refusal> {
    let outcome = profile
        .check_artifact_candidates(PDF_TARGET, roots, Limits::default(), 1, |_| Ok(()))
        .map_err(|error| refusal("constraints_ast", error.to_string()))?;
    let resolution = match outcome {
        CandidateOutcome::Accepted { resolution, .. } | CandidateOutcome::Discrete(resolution) => {
            resolution
        }
        CandidateOutcome::Stopped { .. } => {
            return Err(refusal(
                "constraints_ast",
                "no preview candidate was selected".to_owned(),
            ))
        }
    };
    let Outcome::Satisfied(solution) = resolution.outcome else {
        return Err(refusal(
            "constraints_ast",
            resolution.explanations.join("\n"),
        ));
    };
    if let Some(field) = solution
        .open_facts
        .first()
        .map(|fact| fact.field.as_str())
        .or_else(|| {
            resolution
                .unresolved_unbounded_fields
                .first()
                .map(String::as_str)
        })
    {
        return Err(Refusal {
            code: "release_unknown_blocking",
            field: field.to_owned(),
            message: "record the observation used by this preview's rules".to_owned(),
        });
    }
    Ok(solution)
}

fn refusal(field: &str, message: String) -> Refusal {
    Refusal {
        code: "pdf_profile_preview_refused",
        field: field.to_owned(),
        message,
    }
}
