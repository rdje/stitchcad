//! A Factory Profile observation binds one claim to the exact receiver run.
#![allow(clippy::expect_used, clippy::panic)]

use sc_constraints::Rational;
use sc_profiles::{
    ContentVersion, EvidenceBadge, EvidenceLedger, EvidenceRecord, ObservationResult, ParamValue,
    Profile, RevocationRecord,
};
use sc_store::{parse, MemoryRepository, Project, ProjectStore, Value};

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
            "artifact_hashes[0]",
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

fn second_observation(id: &str, result: &str, supersedes: Option<&str>) -> EvidenceRecord {
    let Value::Object(mut text) = read(OBSERVATION).to_value() else {
        panic!("canonical object");
    };
    text.insert("id".to_owned(), Value::Text(id.to_owned()));
    text.insert("result".to_owned(), Value::Text(result.to_owned()));
    if let Some(previous) = supersedes {
        text.insert("supersedes".to_owned(), Value::Text(previous.to_owned()));
    }
    EvidenceRecord::read(&Value::Object(text)).expect("observation")
}

fn withdrawal(id: &str, subject: &str) -> RevocationRecord {
    let text = format!(
        r#"{{"id":"{id}","revokes":"{subject}","observer":"Review operator","date":"2024-03-01","reason":"Receiver run withdrawn"}}"#
    );
    RevocationRecord::read(&parse(&text).expect("withdrawal text")).expect("withdrawal")
}

#[test]
fn scoped_badges_follow_supersession_and_withdrawal_after_reopen() {
    let original = read(OBSERVATION);
    let other_run = read(&OBSERVATION.replace("\"13.2\"", "\"13.3\""));
    let other_claim = read(&OBSERVATION.replace("max_cutting_width_mm", "min_knife_radius_mm"));
    let corrected = second_observation("ev:corrected", "rejected", Some(original.id()));
    let revoked = withdrawal("ev:withdrawn", corrected.id());
    let mut ledger = EvidenceLedger::default();
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::NoEvidence);
    ledger.append(original.clone()).expect("first observation");
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Accepted);
    assert_eq!(ledger.badge(other_run.scope()), EvidenceBadge::NoEvidence);
    assert_eq!(ledger.badge(other_claim.scope()), EvidenceBadge::NoEvidence);
    ledger.append(corrected.clone()).expect("replacement");
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Rejected);
    ledger.revoke(revoked.clone()).expect("withdrawal");
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Revoked);

    let mut repository = MemoryRepository::new();
    let (mut store, _) = ProjectStore::open(&mut repository).expect("open store");
    let mut project = Project::new();
    ledger.stage(&mut project).expect("stage evidence");
    store.save(&project).expect("save");
    let reopened = store.load().expect("reopen project");
    let evidence = EvidenceLedger::load(&reopened.project).expect("reopen ledger");
    assert_eq!(evidence, ledger);
    assert_eq!(evidence.badge(original.scope()), EvidenceBadge::Revoked);
    assert_eq!(evidence.observation(original.id()), Some(&original));
    assert_eq!(evidence.observation(corrected.id()), Some(&corrected));
    assert_eq!(evidence.revocation(revoked.id()), Some(&revoked));
}

#[test]
fn failed_changes_leave_the_ledger_and_saved_history_intact() {
    let original = read(OBSERVATION);
    let mut ledger = EvidenceLedger::default();
    let mut project = Project::new();
    ledger.append(original.clone()).expect("first observation");
    ledger.stage(&mut project).expect("stage original");
    let before = ledger.to_value();
    assert_eq!(
        ledger.append(original.clone()).expect_err("duplicate").code,
        "evidence_id_used"
    );
    let bad_replacement = second_observation("ev:wrong", "rejected", Some(original.id()));
    let text = bad_replacement
        .to_value()
        .to_text()
        .replace("\"13.2\"", "\"13.3\"");
    let refusal = ledger.append(read(&text)).expect_err("different scope");
    assert_eq!(
        (refusal.code, refusal.field.as_str()),
        ("evidence_scope_mismatch", "supersedes")
    );
    let refusal = ledger
        .revoke(withdrawal("ev:lost", "ev:missing"))
        .expect_err("missing subject");
    assert_eq!(
        (refusal.code, refusal.field.as_str()),
        ("evidence_link_missing", "revokes")
    );
    assert_eq!(ledger.to_value(), before);
    let unlinked = format!(
        r#"{{"schema_version":1,"events":[{{"observation":{}}}]}}"#,
        bad_replacement.to_value().to_text()
    );
    let parsed = parse(&unlinked).expect("an unreadable ledger");
    let errors = EvidenceLedger::read(&parsed).expect_err("no predecessor in event stream");
    assert!(errors
        .iter()
        .any(|error| error.field == "events[0].observation.supersedes"));
    let refusals = EvidenceLedger::default()
        .stage(&mut project)
        .expect_err("history removal");
    assert!(refusals
        .iter()
        .any(|refusal| refusal.code == "evidence_history_changed"));
    let mut divergent = EvidenceLedger::default();
    divergent
        .append(second_observation(original.id(), "rejected", None))
        .expect("divergent event");
    assert!(divergent.stage(&mut project).is_err());
    assert_eq!(EvidenceLedger::load(&project).expect("untouched"), ledger);
}

#[test]
fn independent_observations_can_conflict_without_overwriting_a_result() {
    let original = read(OBSERVATION);
    let opposite = second_observation("ev:opposite", "rejected", None);
    let undecided = second_observation("ev:inconclusive", "inconclusive", None);
    let mut ledger = EvidenceLedger::default();
    ledger.append(undecided).expect("inconclusive");
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Inconclusive);
    ledger.append(original.clone()).expect("acceptance");
    ledger.append(opposite.clone()).expect("rejection");
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Conflicting);
    ledger
        .revoke(withdrawal("ev:withdrawn", opposite.id()))
        .expect("withdraw rejection");
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Accepted);
    assert_eq!(ledger.observation(opposite.id()), Some(&opposite));
}

const PROFILE: &str = r#"{
  "profile_id":"acme-cmt","schema_version":"2.0","content_version":"1.3.1",
  "system":{"vendor":"Lectra","product":"Modaris","version_range":["13.x"]},
  "accepts":["dxf-aama-named"],
  "parameters":[
    {"name":"max_cutting_width_mm","type":"f32","value":"1520.5","state":"known",
     "evidence":["ev:2024-02-29:width#acme"]},
    {"name":"units","type":"enum","domain":["mm","cm"],"value":"mm","state":"known"}
  ],
  "constraints_ast":[],
  "composition":{"precedence":["hard_restriction","factory_override","preference","default"]}
}"#;

#[test]
fn profile_citations_keep_the_observed_version_and_other_fields_stay_unverified() {
    let original = read(OBSERVATION);
    let mut ledger = EvidenceLedger::default();
    ledger.append(original.clone()).expect("width observation");
    let mut project = Project::new();
    ledger.stage(&mut project).expect("stage evidence");
    let mut ledger = EvidenceLedger::load(&project).expect("saved ledger");
    let input = parse(PROFILE).expect("profile document");
    let profile = Profile::read_with_ledger(&input, &ledger).expect("matches width claim");
    assert_eq!(profile.content_version, ContentVersion(1, 3, 1));
    assert_eq!(original.scope().content_version(), ContentVersion(1, 3, 0));
    assert_eq!(profile.known_without_evidence(), ["units"]);
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Accepted);
    let newer = read(&OBSERVATION.replace("1.3.0", "1.3.1"));
    assert_eq!(ledger.badge(newer.scope()), EvidenceBadge::NoEvidence);
    ledger
        .revoke(withdrawal("ev:withdrawn", original.id()))
        .expect("withdrawal");
    assert_eq!(Profile::read_with_ledger(&input, &ledger), Ok(profile));
    assert_eq!(ledger.badge(original.scope()), EvidenceBadge::Revoked);
}

#[test]
fn profile_citations_refuse_wrong_claims_even_when_their_ids_exist() {
    let mut ledger = EvidenceLedger::default();
    ledger.append(read(OBSERVATION)).expect("observation");
    for (before, after) in [
        ("\"1.3.1\"", "\"1.2.9\""),
        ("\"1520.5\"", "\"1500\""),
        ("\"max_cutting_width_mm\"", "\"min_knife_radius_mm\""),
        ("\"Modaris\"", "\"Other product\""),
        ("\"13.x\"", "\"13.1\""),
        ("\"dxf-aama-named\"", "\"dxf-astm-num-r13\""),
    ] {
        let changed = parse(&PROFILE.replace(before, after)).expect("profile");
        let refusals = Profile::read_with_ledger(&changed, &ledger).expect_err("wrong claim");
        let [refusal] = refusals.as_slice() else {
            panic!("{refusals:?}");
        };
        assert_eq!(refusal.code, "profile_evidence_scope", "{before}");
        assert!(refusal.field.ends_with(".evidence[0]"), "{refusal:?}");
    }

    let dangling =
        parse(&PROFILE.replace("ev:2024-02-29:width#acme", "ev:missing")).expect("profile");
    let refusals = Profile::read_with_ledger(&dangling, &ledger).expect_err("missing observation");
    assert!(refusals
        .iter()
        .any(|refusal| refusal.code == "profile_evidence_dangling"));
}

#[test]
fn profile_evidence_respects_explicit_boolean_domains() {
    let mut ledger = EvidenceLedger::default();
    for (id, value) in [("ev:swap-false", "false"), ("ev:swap-true", "true")] {
        let observation = OBSERVATION
            .replace("ev:2024-02-29:width#acme", id)
            .replace("max_cutting_width_mm", "cut_sew_swap")
            .replace("\"1520.50\"", value);
        ledger
            .append(read(&observation))
            .expect("Boolean observation");
    }
    let mut input = parse(PROFILE).expect("profile document");
    let Value::Object(fields) = &mut input else {
        panic!("profile fields");
    };
    for (parameter, should_allow) in [
        (
            r#"{"name":"cut_sew_swap","type":"bool","state":"choice","domain":[false],"evidence":["ev:swap-true"]}"#,
            false,
        ),
        (
            r#"{"name":"cut_sew_swap","type":"bool","state":"preference","value":false,"provenance":"Factory notes","domain":[false],"evidence":["ev:swap-true"]}"#,
            false,
        ),
        (
            r#"{"name":"cut_sew_swap","type":"bool","state":"choice","domain":[false],"evidence":["ev:swap-false"]}"#,
            true,
        ),
        (
            r#"{"name":"cut_sew_swap","type":"bool","state":"choice","domain":[false,true],"evidence":["ev:swap-true"]}"#,
            true,
        ),
        (
            r#"{"name":"cut_sew_swap","type":"bool","state":"choice","evidence":["ev:swap-true"]}"#,
            true,
        ),
        (
            r#"{"name":"cut_sew_swap","type":"bool","state":"preference","value":false,"provenance":"Factory notes","evidence":["ev:swap-true"]}"#,
            true,
        ),
    ] {
        fields.insert(
            "parameters".to_owned(),
            Value::List(vec![parse(parameter).expect("Boolean declaration")]),
        );
        let candidate = Value::Object(fields.clone());
        let result = Profile::read_with_ledger(&candidate, &ledger);
        if should_allow {
            result.expect("evidence for a selectable value");
        } else {
            let refusal = result.expect_err("an excluded value is not a selectable claim");
            let [refusal] = refusal.as_slice() else {
                panic!("{refusal:?}");
            };
            assert_eq!(refusal.code, "profile_evidence_scope");
            assert_eq!(refusal.field, "parameters[cut_sew_swap].evidence[0]");
        }
    }
}
