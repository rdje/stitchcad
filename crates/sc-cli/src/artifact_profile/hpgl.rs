//! Factory Profile settings used by the HPGL draft writer.

use super::{
    field_decision, format_record, format_refusal, geometry_resolution, notch_count,
    optional_field, require_profile_pin, required_field, scalar_candidate_fields,
    unresolved_record, DraftShrinkage, DxfFieldDecision,
};
use sc_artifacts::{
    write_hpgl_draft_with_notices, write_hpgl_review, Flattening, HpglArtifact,
    HpglBoundarySettings, HpglDraftNotice, HpglDraftSettings, HpglPathSettings, HpglReviewSettings,
    MarkKind, Pattern, HPGL_TARGET,
};
use sc_constraints::{Limits, Outcome, Solution};
use sc_core::{
    command::{ArtifactDisposition, ArtifactImpact, ArtifactStage},
    ontology::SelectedProfilePin,
};
use sc_profiles::{
    check_cutting_width, CandidateOutcome, GeometryRejection, Kind, ParamValue, Profile, Refusal,
    Resolve, State, SCHEMA_VERSION,
};
use sc_store::Value;
use std::collections::BTreeMap;
use std::num::NonZeroU8;

const PEN_FIELD: &str = "hpgl_pens";

pub(crate) fn write_profile_hpgl_draft(
    pin: &SelectedProfilePin,
    profile: &Profile,
    roll_width_um: i64,
    flattening: Flattening,
    redraw: impl FnMut(&Solution, &DraftShrinkage<'_>, bool) -> Result<Pattern, GeometryRejection>,
) -> Result<HpglArtifact, Refusal> {
    require_profile_pin(pin, profile, HPGL_TARGET)?;
    let parameter = required_field(profile, PEN_FIELD, Kind::PenMap)?;
    let decision = field_decision(parameter, ArtifactStage::Draft, None);
    if decision.policy.disposition() == ArtifactDisposition::Block {
        return Err(format_refusal(
            &decision,
            "release_unknown_blocking",
            "ask a person to record the pen assignments",
        ));
    }
    if parameter.state == State::Preference {
        return Err(format_refusal(
            &decision,
            "hpgl_pen_preference_unsupported",
            "this draft can show known or assumed pen assignments",
        ));
    }
    let Some(ParamValue::Pens(assignments)) = parameter.value.as_ref() else {
        return Err(format_refusal(
            &decision,
            "profile_field_missing",
            "declare the pen assignments",
        ));
    };

    let open_allowance = open_allowance(profile)?;
    let plot_cut = open_allowance.is_none();
    let shrinkage = DraftShrinkage::bind(profile)?;
    let (drawing, flattening, solution) =
        check_candidate(profile, flattening, &shrinkage, plot_cut, redraw)?;
    let (pens, used_pens) = plot_pens(profile, &drawing, assignments, plot_cut)?;
    let mut fields = BTreeMap::from([(PEN_FIELD.to_owned(), format_record(&decision, used_pens))]);
    let mut notices = Vec::new();
    let mut unresolved = Vec::new();
    if let Some((field, resolve)) = open_allowance {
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
        )
        .map_err(|error| refused("drawing", error.to_string()))?;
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
        Value::Object(scalar_candidate_fields(profile, &solution, |name| {
            fields.contains_key(name)
        })),
    );
    record.insert(
        "factory_format".to_owned(),
        Value::Object(BTreeMap::from([
            (
                "profile_id".to_owned(),
                Value::Text(profile.profile_id.clone()),
            ),
            (
                "schema_version".to_owned(),
                Value::Text(SCHEMA_VERSION.to_owned()),
            ),
            (
                "content_version".to_owned(),
                Value::Text(profile.content_version.to_string()),
            ),
            ("fields".to_owned(), Value::Object(fields)),
        ])),
    );
    if !unresolved.is_empty() {
        record.insert(
            "factory_unresolved_fields".to_owned(),
            Value::List(unresolved),
        );
    }
    artifact.record = Value::Object(record).to_text();
    Ok(artifact)
}

fn open_allowance(profile: &Profile) -> Result<Option<(DxfFieldDecision<'_>, Resolve)>, Refusal> {
    let Some(parameter) = optional_field(profile, "seam_allowance_policy", Kind::Enum)? else {
        return Ok(None);
    };
    if parameter.state != State::Unknown {
        return Err(unsupported_field(&parameter.name));
    }
    let field = field_decision(
        parameter,
        ArtifactStage::Draft,
        Some(ArtifactImpact::Allowance),
    );
    let resolve = geometry_resolution(&field, "seam allowance policy")?;
    Ok(Some((field, resolve)))
}

fn unsupported_field(field: &str) -> Refusal {
    Refusal {
        code: "hpgl_profile_field_unsupported",
        field: format!("parameters[{field}]"),
        message: "the plotter draft does not yet apply this setting".to_owned(),
    }
}

struct PlotPens {
    draw: NonZeroU8,
    cut: Option<NonZeroU8>,
    notch: Option<NonZeroU8>,
    drill: Option<NonZeroU8>,
}

impl PlotPens {
    fn write(
        self,
        drawing: &Pattern,
        flattening: Flattening,
        roll_width_um: i64,
        assumed_pens: bool,
        notices: &[HpglDraftNotice],
    ) -> Result<HpglArtifact, sc_artifacts::HpglError> {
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
            write_hpgl_draft_with_notices(drawing, flattening, settings, notices)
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
    profile: &Profile,
    drawing: &Pattern,
    assignments: &BTreeMap<String, i64>,
    plot_cut: bool,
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
    let has_notch = plot_cut && drawing.pieces.iter().any(|piece| notch_count(piece) > 0);
    let has_drill = marks().any(|mark| mark.kind == MarkKind::Drill);
    let notch = has_notch.then(|| pen("notch")).transpose()?;
    let drill = has_drill.then(|| pen("drill")).transpose()?;
    if has_notch
        && profile
            .parameters
            .iter()
            .any(|parameter| parameter.name == "notch_geometry")
    {
        return Err(unsupported_field("notch_geometry"));
    }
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

fn check_candidate(
    profile: &Profile,
    flattening: Flattening,
    shrinkage: &DraftShrinkage<'_>,
    plot_cut: bool,
    mut redraw: impl FnMut(&Solution, &DraftShrinkage<'_>, bool) -> Result<Pattern, GeometryRejection>,
) -> Result<(Pattern, Flattening, Solution), Refusal> {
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
    let roots: Vec<_> = ["max_cutting_width_mm", "min_knife_radius_mm"]
        .into_iter()
        .filter(|field| {
            plot_cut
                && profile
                    .parameters
                    .iter()
                    .any(|parameter| parameter.name == *field)
        })
        .collect();
    let mut checked = None;
    let mut transform_failure = None;
    let outcome = profile
        .check_artifact_candidates(HPGL_TARGET, &roots, Limits::default(), 16, |solution| {
            transform_failure = None;
            let drawing = redraw(solution, shrinkage, plot_cut)?;
            let (drawing, flattening) = match *shrinkage {
                DraftShrinkage::Resolved(_, _, scale) if !scale.is_identity() => scale
                    .drawing(&drawing, flattening, plot_cut)
                    .map_err(|error| {
                        let rejection = GeometryRejection {
                            fields: vec![error.field.clone()],
                            message: error.message.clone(),
                        };
                        transform_failure = Some(error);
                        rejection
                    })?,
                _ => (drawing, flattening),
            };
            if plot_cut {
                check_cutting_width(solution, &drawing)?;
            }
            checked = Some((drawing, flattening, solution.clone()));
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
                        "ask a person to record the value for this plotter draft".to_owned(),
                    ));
                }
            }
            Err(search_failure(resolution.explanations.join("\n")))
        }
        CandidateOutcome::Stopped {
            rejected, reason, ..
        } => {
            if let Some(error) = transform_failure {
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
