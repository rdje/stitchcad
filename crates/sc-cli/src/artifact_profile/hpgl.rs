//! Factory Profile settings used by the HPGL writer.

use super::composition::NOTCH_FIELD;
use super::cut::{select_cut_notches, CutContour, ProfileAllowance, ALLOWANCE_FIELD, KNIFE_FIELD};
use super::logical_notches::{prepare_logical_notches, requested_notch_context, LogicalNotches};
use super::{
    factory_format_record, field_decision, format_record, format_refusal, notch_count,
    require_profile_pin, required_field, scalar_candidate_fields, unresolved_record, DraftGeometry,
    DraftShrinkage, DxfFieldDecision,
};
use sc_artifacts::{
    write_hpgl_draft_with_cut_labels, write_hpgl_draft_with_logical_notches,
    write_hpgl_draft_with_notch_geometry, write_hpgl_review, Flattening, HpglArtifact,
    HpglBoundarySettings, HpglDraftNotice, HpglDraftSettings, HpglError, HpglPathSettings,
    HpglReviewSettings, MarkKind, NotchGeometry, Pattern, HPGL_TARGET,
};
use sc_constraints::{Limits, Origin, Outcome, Solution};
use sc_core::{
    command::{ArtifactDisposition, ArtifactStage},
    ontology::SelectedProfilePin,
};
use sc_profiles::{
    check_cutting_width, CandidateOutcome, GeometryRejection, Kind, NotchContext, ParamValue,
    Profile, Refusal,
};
use sc_store::Value;
use std::collections::BTreeMap;
use std::num::NonZeroU8;

const PEN_FIELD: &str = "hpgl_pens";

pub(crate) struct ProfilePlotPolicy<'a> {
    pub(crate) notch_context: Option<&'a Value>,
    pub(crate) stage: ArtifactStage,
    pub(crate) cut_labels: Option<&'a BTreeMap<String, String>>,
}

pub(super) fn format_decision(
    profile: &Profile,
    stage: ArtifactStage,
) -> Result<DxfFieldDecision<'_>, Refusal> {
    let parameter = required_field(profile, PEN_FIELD, Kind::PenMap)?;
    Ok(field_decision(parameter, stage, None))
}

pub(crate) fn write_profile_hpgl(
    pin: &SelectedProfilePin,
    profile: &Profile,
    roll_width_um: i64,
    flattening: Flattening,
    policy: ProfilePlotPolicy<'_>,
    redraw: impl FnMut(&Solution, &DraftShrinkage<'_>, CutContour) -> Result<Pattern, GeometryRejection>,
) -> Result<HpglArtifact, Refusal> {
    let ProfilePlotPolicy {
        notch_context,
        stage,
        cut_labels,
    } = policy;
    require_profile_pin(pin, profile, HPGL_TARGET)?;
    let decision = format_decision(profile, stage)?;
    let parameter = decision.parameter;
    if decision.policy.disposition() == ArtifactDisposition::Block {
        return Err(format_refusal(
            &decision,
            "release_unknown_blocking",
            "ask a person to record the pen assignments",
        ));
    }
    let Some(ParamValue::Pens(assignments)) = parameter.value.as_ref() else {
        return Err(format_refusal(
            &decision,
            "profile_field_missing",
            "declare the pen assignments",
        ));
    };

    let allowance = ProfileAllowance::bind(profile, stage)?;
    let shrinkage = DraftShrinkage::bind(profile, stage)?;
    let notch_context = if stage == ArtifactStage::Production {
        Some(NotchContext::Production)
    } else {
        requested_notch_context(notch_context)
    };
    let PreparedPlot {
        drawing,
        flattening,
        solution,
        contour,
        allowance_field,
        notches,
        logical_notches,
    } = check_candidate(
        profile,
        flattening,
        &shrinkage,
        allowance,
        notch_context,
        stage,
        redraw,
    )?;
    let (pens, used_pens) = plot_pens(
        &drawing,
        assignments,
        contour.plots_cut(),
        logical_notches.as_ref(),
    )?;
    if stage == ArtifactStage::Production {
        pens.require_distinct_cutting_and_marking()?;
    }
    let mut fields = BTreeMap::from([(PEN_FIELD.to_owned(), format_record(&decision, used_pens))]);
    let mut notices = Vec::new();
    if decision.policy.preference_badge() {
        notices.push(HpglDraftNotice::PreferredPenMap);
    }
    let mut unresolved = Vec::new();
    let mut assumed_notch = logical_notches
        .as_ref()
        .is_some_and(|notches| notches.assumed);
    let mut preferred_notch = logical_notches
        .as_ref()
        .is_some_and(|notches| notches.preferred);
    let notch_geometry = match notches {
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
        || logical_notches
            .as_ref()
            .is_some_and(LogicalNotches::has_omissions)
    {
        notices.push(HpglDraftNotice::OpenNotches);
    }
    if assumed_notch {
        notices.push(HpglDraftNotice::AssumedNotchGeometry);
    }
    if preferred_notch {
        notices.push(HpglDraftNotice::PreferredNotchGeometry);
    }
    if let ProfileAllowance::Open(field, resolve) = allowance {
        notices.push(HpglDraftNotice::OpenCutContours);
        unresolved.push(unresolved_record(
            &field,
            resolve,
            "cut_boundary_and_notch_strokes_omitted",
            drawing
                .pieces
                .iter()
                .map(|piece| (piece, Some(notch_count(piece))))
                .collect(),
        ));
    }
    if contour == CutContour::Net {
        notices.push(HpglDraftNotice::DownstreamAllowance);
    }
    if let Some((field, value)) = allowance_field {
        if field.policy.disposition() == ArtifactDisposition::Badge {
            notices.push(HpglDraftNotice::AssumedAllowance);
        }
        if field.policy.preference_badge() {
            notices.push(HpglDraftNotice::PreferredAllowance);
        }
        fields.insert(ALLOWANCE_FIELD.to_owned(), format_record(&field, value));
    }
    match shrinkage {
        DraftShrinkage::Undeclared => {}
        DraftShrinkage::Open(field, resolve) => {
            notices.push(HpglDraftNotice::UncompensatedShrinkage);
            unresolved.push(unresolved_record(
                &field,
                resolve,
                "shrinkage_compensation_omitted",
                drawing.pieces.iter().map(|piece| (piece, None)).collect(),
            ));
        }
        DraftShrinkage::Resolved(field, value, _) => {
            if field.policy.disposition() == ArtifactDisposition::Badge {
                notices.push(HpglDraftNotice::AssumedShrinkage);
            }
            if field.policy.preference_badge() {
                notices.push(HpglDraftNotice::PreferredShrinkage);
            }
            fields.insert(
                field.parameter.name.clone(),
                format_record(&field, value.to_value()),
            );
        }
    }
    let candidate_fields =
        scalar_candidate_fields(profile, &solution, |name| fields.contains_key(name));
    let mut origins = solution
        .selections
        .iter()
        .filter(|selection| candidate_fields.contains_key(&selection.name))
        .map(|selection| &selection.origin);
    if origins.clone().any(|origin| *origin == Origin::Assumed) {
        notices.push(HpglDraftNotice::AssumedProfileValues);
    }
    if origins.any(|origin| {
        matches!(
            origin,
            Origin::PreferenceHeld | Origin::PreferenceOverridden(_)
        )
    }) {
        notices.push(HpglDraftNotice::ProfilePreferences);
    }
    let refused = |field: &str, message: String| Refusal {
        code: "hpgl_draft_refused",
        field: field.to_owned(),
        message,
    };
    let mut artifact = pens
        .write(
            &drawing,
            flattening,
            roll_width_um,
            decision.policy.disposition() == ArtifactDisposition::Badge,
            &notices,
            PlotAnnotations {
                notch_geometry,
                logical_notches: logical_notches.as_ref(),
                cut_labels,
            },
        )
        .map_err(|error| {
            let field = if matches!(
                notch_geometry,
                NotchGeometry::Slit { .. } | NotchGeometry::V { .. }
            ) && matches!(
                error,
                HpglError::InvalidNotch { .. } | HpglError::InvalidStroke { role: "notch", .. }
            ) {
                "parameters[notch_geometry]"
            } else {
                "drawing"
            };
            refused(field, error.to_string())
        })?;
    let Value::Object(mut record) =
        sc_store::parse(&artifact.record).map_err(|error| refused("record", error.to_string()))?
    else {
        return Err(refused(
            "record",
            "the HPGL record must be an object".to_owned(),
        ));
    };
    record.insert(
        "factory_candidate_fields".to_owned(),
        Value::Object(candidate_fields),
    );
    record.insert(
        "factory_format".to_owned(),
        factory_format_record(profile, fields),
    );
    if !unresolved.is_empty() {
        record.insert(
            "factory_unresolved_fields".to_owned(),
            Value::List(unresolved),
        );
    }
    if let Some(notches) = logical_notches {
        record.insert("factory_logical_notches".to_owned(), notches.record);
    }
    if !matches!(allowance, ProfileAllowance::Undeclared) {
        record.insert("seam_allowance".to_owned(), contour.allowance_record());
    }
    if let (CutContour::Net, Some(Value::List(losses))) = (contour, record.get_mut("losses")) {
        losses.push(Value::Text(
            "cut_boundary_and_cut_notch_strokes_omitted_for_downstream_allowance".to_owned(),
        ));
    }
    artifact.record = Value::Object(record).to_text();
    Ok(artifact)
}

struct PlotPens {
    draw: NonZeroU8,
    cut: Option<NonZeroU8>,
    notch: Option<NonZeroU8>,
    drill: Option<NonZeroU8>,
}

struct PlotAnnotations<'a> {
    notch_geometry: NotchGeometry,
    logical_notches: Option<&'a LogicalNotches>,
    cut_labels: Option<&'a BTreeMap<String, String>>,
}

impl PlotPens {
    fn require_distinct_cutting_and_marking(&self) -> Result<(), Refusal> {
        let marking = [("draw", Some(self.draw)), ("drill", self.drill)];
        for (role, pen) in [("cut", self.cut), ("notch", self.notch)] {
            let Some(pen) = pen else { continue };
            if let Some((other, _)) = marking.iter().find(|(_, marked)| *marked == Some(pen)) {
                return Err(Refusal {
                    code: "hpgl_pen_assignment",
                    field: format!("parameters[{PEN_FIELD}].value.{role}"),
                    message: format!("{role} and {other} share pen {pen}. Production needs distinct cutting and marking channels."),
                });
            }
        }
        Ok(())
    }

    fn write(
        self,
        drawing: &Pattern,
        flattening: Flattening,
        roll_width_um: i64,
        assumed_pens: bool,
        notices: &[HpglDraftNotice],
        annotations: PlotAnnotations<'_>,
    ) -> Result<HpglArtifact, sc_artifacts::HpglError> {
        let PlotAnnotations {
            notch_geometry,
            logical_notches,
            cut_labels,
        } = annotations;
        if let Some(cut) = self.cut {
            let settings = HpglDraftSettings {
                paths: HpglPathSettings {
                    boundaries: HpglBoundarySettings {
                        roll_width_um,
                        cut,
                        draw: self.draw,
                    },
                    notch: self.notch,
                    drill: self.drill,
                },
                assumed_pens,
            };
            if let Some(labels) = cut_labels {
                write_hpgl_draft_with_cut_labels(
                    drawing,
                    flattening,
                    settings,
                    notices,
                    notch_geometry,
                    logical_notches.map(|notches| &notches.geometry),
                    labels,
                )
            } else if let Some(notches) = logical_notches {
                write_hpgl_draft_with_logical_notches(
                    drawing,
                    flattening,
                    settings,
                    notices,
                    notch_geometry,
                    &notches.geometry,
                )
            } else {
                write_hpgl_draft_with_notch_geometry(
                    drawing,
                    flattening,
                    settings,
                    notices,
                    notch_geometry,
                )
            }
        } else {
            let settings = HpglReviewSettings {
                roll_width_um,
                draw: self.draw,
                drill: self.drill,
                assumed_pens,
            };
            write_hpgl_review(drawing, flattening, settings, notices)
        }
    }
}

fn plot_pens(
    drawing: &Pattern,
    assignments: &BTreeMap<String, i64>,
    plot_cut: bool,
    logical_notches: Option<&LogicalNotches>,
) -> Result<(PlotPens, Value), Refusal> {
    let mut used = BTreeMap::new();
    let mut pen = |role: &str| {
        let value = assignments
            .get(role)
            .and_then(|value| u8::try_from(*value).ok())
            .and_then(NonZeroU8::new)
            .ok_or_else(|| Refusal {
                code: "hpgl_pen_assignment",
                field: format!("parameters[{PEN_FIELD}].value.{role}"),
                message: format!("assign a pen from 1 through 255 for {role}"),
            })?;
        used.insert(role.to_owned(), Value::Int(i64::from(value.get())));
        Ok(value)
    };
    let cut = plot_cut.then(|| pen("cut")).transpose()?;
    let draw = pen("draw")?;
    let marks = || drawing.pieces.iter().flat_map(|piece| &piece.marks);
    let has_notch = plot_cut
        && marks().any(|mark| match mark.kind {
            MarkKind::ProfileNotch(bindings) => {
                logical_notches.is_some_and(|notches| notches.draws(bindings))
            }
            kind => kind.is_cut_notch(),
        });
    let has_drill = marks().any(|mark| mark.kind == MarkKind::Drill);
    let notch = has_notch.then(|| pen("notch")).transpose()?;
    let drill = has_drill.then(|| pen("drill")).transpose()?;
    Ok((
        PlotPens {
            cut,
            draw,
            notch,
            drill,
        },
        Value::Object(used),
    ))
}

struct PreparedPlot<'a> {
    drawing: Pattern,
    flattening: Flattening,
    solution: Solution,
    contour: CutContour,
    allowance_field: Option<(DxfFieldDecision<'a>, Value)>,
    notches: DraftGeometry<'a, NotchGeometry>,
    logical_notches: Option<LogicalNotches>,
}

fn check_candidate<'a>(
    profile: &'a Profile,
    flattening: Flattening,
    shrinkage: &DraftShrinkage<'_>,
    allowance: ProfileAllowance<'a>,
    notch_context: Option<NotchContext>,
    stage: ArtifactStage,
    mut redraw: impl FnMut(
        &Solution,
        &DraftShrinkage<'_>,
        CutContour,
    ) -> Result<Pattern, GeometryRejection>,
) -> Result<PreparedPlot<'a>, Refusal> {
    let refuse = |code, field: String, message: String| Refusal {
        code,
        field,
        message,
    };
    let search_failure = |message| {
        refuse(
            "hpgl_profile_constraints",
            "constraints_ast".to_owned(),
            message,
        )
    };
    let operation = if stage == ArtifactStage::Production {
        "plotter production check"
    } else {
        "plotter draft"
    };
    let plot_cut = !matches!(allowance, ProfileAllowance::Open(..));
    let mut roots: Vec<_> = ["max_cutting_width_mm", KNIFE_FIELD]
        .into_iter()
        .filter(|field| {
            plot_cut
                && profile
                    .parameters
                    .iter()
                    .any(|parameter| parameter.name == *field)
        })
        .collect();
    if matches!(allowance, ProfileAllowance::Declared(_)) {
        roots.push(ALLOWANCE_FIELD);
    }
    let mut checked = None;
    let mut candidate_failure = None;
    let outcome = profile
        .check_artifact_candidates(HPGL_TARGET, &roots, Limits::default(), 16, |solution| {
            candidate_failure = None;
            let mut reject = |error: Refusal| {
                let rejection = GeometryRejection {
                    fields: vec![error.field.clone()],
                    message: error.message.clone(),
                };
                candidate_failure = Some(error);
                rejection
            };
            let (contour, allowance_field) = allowance.select(solution).map_err(&mut reject)?;
            let mut drawing = redraw(solution, shrinkage, contour)?;
            if contour == CutContour::Net {
                for piece in &mut drawing.pieces {
                    piece.cut.clone_from(&piece.sew);
                    piece.marks.retain(|mark| mark.kind == MarkKind::Drill);
                }
            }
            let notches = if contour == CutContour::WithAllowance {
                let notches =
                    select_cut_notches(profile, &drawing, stage, operation).map_err(&mut reject)?;
                if matches!(notches, DraftGeometry::Open(_)) {
                    for piece in &mut drawing.pieces {
                        piece.marks.retain(|mark| {
                            matches!(mark.kind, MarkKind::Drill | MarkKind::ProfileNotch(_))
                        });
                    }
                }
                notches
            } else {
                DraftGeometry::Authored
            };
            let logical_notches = if contour == CutContour::WithAllowance {
                prepare_logical_notches(&drawing, notch_context, |bindings, context| {
                    profile.notch_artifact_scope(bindings, context, stage)
                })
                .map_err(&mut reject)?
            } else {
                None
            };
            let (drawing, flattening) = match *shrinkage {
                DraftShrinkage::Resolved(_, _, scale) if !scale.is_identity() => scale
                    .drawing(&drawing, flattening, plot_cut, |kind| match kind {
                        MarkKind::ProfileNotch(bindings) => logical_notches
                            .as_ref()
                            .is_some_and(|notches| notches.draws(bindings)),
                        _ => true,
                    })
                    .map_err(reject)?,
                _ => (drawing, flattening),
            };
            if plot_cut {
                check_cutting_width(solution, &drawing)?;
            }
            checked = Some(PreparedPlot {
                drawing,
                flattening,
                solution: solution.clone(),
                contour,
                allowance_field,
                notches,
                logical_notches,
            });
            Ok(())
        })
        .map_err(|error| search_failure(error.to_string()))?;
    match outcome {
        CandidateOutcome::Accepted { .. } => checked
            .ok_or_else(|| search_failure("the checked candidate produced no drawing".to_owned())),
        CandidateOutcome::Discrete(resolution) => {
            if let Outcome::Satisfied(solution) = &resolution.outcome {
                let open = solution
                    .open_facts
                    .first()
                    .map(|fact| &fact.field)
                    .or_else(|| resolution.unresolved_unbounded_fields.first());
                if let Some(open) = open {
                    return Err(refuse(
                        "release_unknown_blocking",
                        open.clone(),
                        format!("ask a person to record the value for this {operation}"),
                    ));
                }
            }
            Err(search_failure(resolution.explanations.join("\n")))
        }
        CandidateOutcome::Stopped {
            rejected, reason, ..
        } => {
            if let Some(error) = candidate_failure {
                return Err(error);
            }
            let mut messages = vec![format!("plotter candidate search stopped ({reason:?})")];
            messages.extend(rejected.iter().map(|rejection| {
                if rejection.fields.is_empty() {
                    rejection.message.clone()
                } else {
                    format!("{}: {}", rejection.fields.join(", "), rejection.message)
                }
            }));
            Err(search_failure(messages.join("\n")))
        }
    }
}
