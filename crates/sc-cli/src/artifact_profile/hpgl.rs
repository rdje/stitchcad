//! Factory pen assignments used by the HPGL draft writer.

use super::{field_decision, format_record, format_refusal, require_profile_pin, required_field};
use sc_artifacts::{
    write_hpgl_draft, Flattening, HpglArtifact, HpglBoundarySettings, HpglDraftSettings,
    HpglPathSettings, MarkKind, Pattern, HPGL_TARGET,
};
use sc_constraints::{Limits, Outcome};
use sc_core::{
    command::{ArtifactDisposition, ArtifactStage},
    ontology::SelectedProfilePin,
};
use sc_profiles::{CandidateOutcome, Kind, ParamValue, Profile, Refusal, State, SCHEMA_VERSION};
use sc_store::Value;
use std::collections::BTreeMap;
use std::num::NonZeroU8;

const PEN_FIELD: &str = "hpgl_pens";

pub(crate) fn write_profile_hpgl_draft(
    pin: &SelectedProfilePin,
    profile: &Profile,
    drawing: &Pattern,
    roll_width_um: i64,
    flattening: Flattening,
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
    let cut = pen("cut")?;
    let draw = pen("draw")?;
    let marks = || drawing.pieces.iter().flat_map(|piece| &piece.marks);
    let has_notch = marks().any(|mark| matches!(mark.kind, MarkKind::SlitNotch | MarkKind::VNotch));
    let has_drill = marks().any(|mark| mark.kind == MarkKind::Drill);
    let notch = has_notch.then(|| pen("notch")).transpose()?;
    let drill = has_drill.then(|| pen("drill")).transpose()?;
    for field in [
        "seam_allowance_policy",
        "shrinkage_xy_pct",
        "max_cutting_width_mm",
        "min_knife_radius_mm",
        "notch_geometry",
    ] {
        if (field != "notch_geometry" || has_notch)
            && profile
                .parameters
                .iter()
                .any(|parameter| parameter.name == field)
        {
            return Err(Refusal {
                code: "hpgl_profile_field_unsupported",
                field: format!("parameters[{field}]"),
                message: "the plotter draft does not yet apply this setting".to_owned(),
            });
        }
    }
    check_rules(profile)?;
    let settings = HpglDraftSettings {
        paths: HpglPathSettings {
            boundaries: HpglBoundarySettings {
                roll_width_um,
                cut,
                draw,
            },
            notch,
            drill,
        },
        assumed_pens: decision.policy.disposition() == ArtifactDisposition::Badge,
    };
    let refused = |field: &str, message: String| Refusal {
        code: "hpgl_draft_refused",
        field: field.to_owned(),
        message,
    };
    let mut artifact = write_hpgl_draft(drawing, flattening, settings)
        .map_err(|error| refused("drawing", error.to_string()))?;
    let Value::Object(mut record) =
        sc_store::parse(&artifact.record).map_err(|error| refused("record", error.to_string()))?
    else {
        return Err(refused(
            "record",
            "the HPGL record must be an object".to_owned(),
        ));
    };
    let pens = format_record(&decision, Value::Object(used));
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
            (
                "fields".to_owned(),
                Value::Object(BTreeMap::from([(PEN_FIELD.to_owned(), pens)])),
            ),
        ])),
    );
    artifact.record = Value::Object(record).to_text();
    Ok(artifact)
}

fn check_rules(profile: &Profile) -> Result<(), Refusal> {
    let refuse = |code, field: String, message: String| Refusal {
        code,
        field,
        message,
    };
    let outcome = profile
        .check_artifact_candidates(HPGL_TARGET, &[], Limits::default(), 1, |_| Ok(()))
        .map_err(|error| {
            refuse(
                "hpgl_profile_constraints",
                "constraints_ast".to_owned(),
                error.to_string(),
            )
        })?;
    match outcome {
        CandidateOutcome::Accepted { .. } => Ok(()),
        CandidateOutcome::Discrete(resolution) => {
            if let Outcome::Satisfied(solution) = &resolution.outcome {
                if let Some(open) = solution.open_facts.first() {
                    return Err(refuse(
                        "release_unknown_blocking",
                        open.field.clone(),
                        "ask a person to record the value for this plotter rule".to_owned(),
                    ));
                }
            }
            Err(refuse(
                "hpgl_profile_constraints",
                "constraints_ast".to_owned(),
                resolution.explanations.join("\n"),
            ))
        }
        CandidateOutcome::Stopped { reason, .. } => Err(refuse(
            "hpgl_profile_constraints",
            "constraints_ast".to_owned(),
            format!("plotter candidate search stopped ({reason:?})"),
        )),
    }
}
