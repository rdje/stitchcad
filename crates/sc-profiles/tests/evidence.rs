//! A Factory Profile observation binds one claim to the exact receiver run.
#![allow(clippy::expect_used, clippy::panic)]

use sc_constraints::Rational;
use sc_profiles::{EvidenceRecord, ObservationResult, ParamValue};
use sc_store::{parse, Value};

const OBSERVATION: &str = r#"{
  "schema_version": 1,
  "id": "ev:2024-02-29:width#acme",
  "claim": {
    "profile_id": "acme-cmt",
    "content_version": "1.3.0",
    "parameter": "max_cutting_width_mm",
    "value": "1520.50"
  },
  "system": {"vendor": "Lectra", "product": "Modaris", "version": "13.2"},
  "target": "dxf-aama-named",
  "import_settings": {"units": "mm"},
  "artifact_hashes": {
    "exports/skirt.dxf": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
  },
  "procedure": "Import the named DXF and measure the cutting width.",
  "observer": "Factory test operator",
  "date": "2024-02-29",
  "result": "accepted"
}"#;

fn read(text: &str) -> EvidenceRecord {
    EvidenceRecord::read(&parse(text).expect("canonical text")).expect("evidence record")
}

#[test]
fn observation_round_trips_one_typed_claim_with_exact_scope() {
    let record = read(OBSERVATION);
    assert_eq!(record.id(), "ev:2024-02-29:width#acme");
    assert_eq!(record.result(), ObservationResult::Accepted);
    assert_eq!(record.scope().profile_id(), "acme-cmt");
    assert_eq!(record.scope().parameter(), "max_cutting_width_mm");
    assert_eq!(
        record.scope().value(),
        &ParamValue::Number(Rational::new(3041, 2).expect("exact width"))
    );
    let serialized = record.to_value().to_text();
    assert!(serialized.contains("\"value\": \"1520.5\""));
    assert_eq!(read(&serialized), record);
    for (before, after) in [
        ("\"1.3.0\"", "\"1.3.1\""),
        ("\"1520.50\"", "\"1521\""),
        ("\"13.2\"", "\"13.3\""),
        ("\"units\": \"mm\"", "\"units\": \"cm\""),
        ("named DXF", "named DXF twice"),
        ("0123456789abcdef", "1123456789abcdef"),
    ] {
        let changed = read(&OBSERVATION.replace(before, after));
        assert_ne!(record.scope(), changed.scope(), "changed {before}");
    }
}

#[test]
fn invalid_evidence_names_each_missing_scope_or_metadata_field() {
    let invalid = OBSERVATION
        .replace("max_cutting_width_mm", "the_whole_profile")
        .replace("\"13.2\"", "\"13.x\"")
        .replace("exports/skirt.dxf", "../skirt.dxf")
        .replace("\"2024-02-29\"", "\"2026-02-29\"")
        .replace("\"accepted\"", "\"verified\"");
    let refusals = EvidenceRecord::read(&parse(&invalid).expect("valid text"))
        .expect_err("cannot use an unscoped observation");
    assert_eq!(
        refusals
            .iter()
            .map(|refusal| refusal.field.as_str())
            .collect::<Vec<_>>(),
        [
            "claim.parameter",
            "system.version",
            "artifact_hashes[../skirt.dxf]",
            "date",
            "result"
        ]
    );
}

#[test]
fn an_observation_can_cite_an_earlier_record_without_editing_it() {
    let original = read(OBSERVATION);
    let Value::Object(mut text) = original.to_value() else {
        panic!("canonical object");
    };
    text.insert("id".to_owned(), Value::Text("ev:review".to_owned()));
    text.insert("result".to_owned(), Value::Text("rejected".to_owned()));
    text.insert(
        "supersedes".to_owned(),
        Value::Text(original.id().to_owned()),
    );
    let update = EvidenceRecord::read(&Value::Object(text)).expect("new observation");
    assert_eq!(update.supersedes(), Some(original.id()));
    assert_eq!(update.scope(), original.scope());
    assert_eq!(update.result(), ObservationResult::Rejected);
    assert_eq!(original.result(), ObservationResult::Accepted);
}
