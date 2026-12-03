use super::{
    concrete_value, factory_format_record, field_decision, format_record, format_refusal,
    require_profile_pin, required_field, scalar_candidate_fields,
};
use sc_artifacts::{
    write_pdf_preview, PageLayout, Pattern, PdfArtifact, PdfPreviewLabels, PDF_TARGET,
};
use sc_constraints::{Limits, Origin, Outcome, Solution};
use sc_core::command::{ArtifactImpact, ArtifactStage};
use sc_core::ontology::SelectedProfilePin;
use sc_profiles::{CandidateOutcome, Kind, Profile, Refusal, State};
use sc_store::Value;
use std::collections::BTreeMap;

const UNITS: &str = "units";

pub(crate) fn write_profile_pdf_preview(
    pin: &SelectedProfilePin,
    profile: &Profile,
    pattern: &Pattern,
    layout: PageLayout,
) -> Result<PdfArtifact, Refusal> {
    require_profile_pin(pin, profile, PDF_TARGET)?;
    let parameter = required_field(profile, UNITS, Kind::Enum)?;
    let mut decision = field_decision(
        parameter,
        ArtifactStage::Preview,
        Some(ArtifactImpact::Units),
    );
    if parameter.state == State::Unknown {
        return Err(format_refusal(
            &decision,
            "release_unknown_blocking",
            "ask a person to record the drawing units",
        ));
    }

    let solution = select_preview_values(profile)?;
    let units = concrete_value(&mut decision, Some(&solution))?;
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
    let labels = PdfPreviewLabels {
        scale_square,
        notice: &notice,
    };
    let mut artifact = write_pdf_preview(pattern, layout, labels)
        .map_err(|error| refusal("drawing", error.to_string()))?;
    let Value::Object(mut record) =
        sc_store::parse(&artifact.record).map_err(|error| refusal("record", error.to_string()))?
    else {
        return Err(refusal(
            "record",
            "the PDF record must be an object".to_owned(),
        ));
    };
    record.insert(
        "factory_format".to_owned(),
        factory_format_record(
            profile,
            BTreeMap::from([(UNITS.to_owned(), format_record(&decision, units))]),
        ),
    );
    record.insert(
        "factory_candidate_fields".to_owned(),
        Value::Object(scalar_candidate_fields(profile, &solution, |name| {
            name == UNITS
        })),
    );
    record.insert(
        "scale_square_label".to_owned(),
        Value::Text(scale_square.to_owned()),
    );
    record.insert("preview_notice".to_owned(), Value::Text(notice));
    artifact.record = Value::Object(record).to_text();
    Ok(artifact)
}

fn select_preview_values(profile: &Profile) -> Result<Solution, Refusal> {
    let outcome = profile
        .check_artifact_candidates(PDF_TARGET, &[UNITS], Limits::default(), 1, |_| Ok(()))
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
