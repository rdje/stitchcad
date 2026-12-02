//! Profile preparation through the normal session draft and the recipe's current inputs.
#![allow(clippy::expect_used, clippy::panic)]

use sc_cli::{Caller, CommandAuthority, Running};
use sc_constraints::{Limits, Outcome, Rational, Value as Operand};
use sc_profiles::{CandidateOutcome, CandidateStop, Profile};
use sc_store::{parse, MemoryRepository, Value};

const SKIRT: &str = include_str!("../../../conformance/reference-skirt/session.json");

fn cutting_profile() -> Profile {
    let value = parse(
        r#"{
          "profile_id":"width-example","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"example","product":"cutter","version_range":["1.x"]},
          "accepts":["dxf-aama-named"],
          "parameters":[{"name":"max_cutting_width_mm","type":"f32","domain":[1,1520],"state":"choice"}],
          "constraints_ast":[],
          "composition":{"precedence":["hard_restriction","factory_override","preference","default"]}
        }"#,
    )
    .expect("profile input");
    Profile::from_value(&value).expect("profile with cutting width choices")
}

#[test]
fn profile_checks_the_actual_drawing_and_keeps_only_the_accepted_candidate() {
    let session = parse(SKIRT).expect("reference skirt");
    let mut running = Running::open(&session, MemoryRepository::new()).expect("open session");
    let draft = session
        .as_object()
        .and_then(|fields| fields.get("steps"))
        .and_then(Value::as_list)
        .expect("session steps")
        .iter()
        .find(|step| {
            step.as_object()
                .and_then(|fields| fields.get("do"))
                .and_then(Value::as_text)
                == Some("draft")
        })
        .expect("draft step");
    running.step(draft).expect("skirt draft");
    let original = running.pattern().expect("drafted pattern").clone();
    let trace = running.trace();
    let profile = cutting_profile();
    let narrow = running
        .prepare_profile_draft(&profile, "dxf-aama-named", Limits::default(), 1)
        .expect("bounded candidate check");
    let CandidateOutcome::Stopped {
        rejected, reason, ..
    } = narrow.outcome()
    else {
        panic!("{narrow:?}");
    };
    assert_eq!(*reason, CandidateStop::AttemptLimit);
    let [rejection] = rejected.as_slice() else {
        panic!("{rejected:?}");
    };
    assert_eq!(rejection.fields, ["parameters[max_cutting_width_mm]"]);
    assert!(rejection.message.contains("skirt_front"));
    assert!(narrow.into_drawing().is_none());
    let roomy = running
        .prepare_profile_draft(&profile, "dxf-aama-named", Limits::default(), 2)
        .expect("check two candidates");
    let CandidateOutcome::Accepted {
        resolution,
        rejected,
    } = roomy.outcome()
    else {
        panic!("{roomy:?}");
    };
    assert_eq!(rejected.len(), 1);
    let Outcome::Satisfied(solution) = &resolution.outcome else {
        panic!("{resolution:?}");
    };
    assert!(solution.selections.iter().any(|selection| {
        selection.name == "max_cutting_width_mm"
            && selection.value == Operand::Number(Rational::int(1520))
    }));
    assert_eq!(roomy.into_drawing().as_ref(), Some(&original));
    assert_eq!(running.pattern(), Some(&original));
    assert_eq!(running.trace(), trace);
    assert_eq!(running.revision(), original.revision);
}

#[test]
fn an_inspection_only_caller_cannot_prepare_a_profile_draft() {
    let session = parse(SKIRT).expect("reference skirt");
    let caller = Caller {
        agent: true,
        authorities: vec![CommandAuthority::Inspect],
    };
    let running = Running::open_as(&session, MemoryRepository::new(), &caller).expect("open");
    let error = running
        .prepare_profile_draft(&cutting_profile(), "dxf-aama-named", Limits::default(), 2)
        .expect_err("generation needs authority");
    assert_eq!(
        error
            .to_value()
            .as_object()
            .and_then(|object| object.get("failed"))
            .and_then(Value::as_text),
        Some("unauthorized")
    );
}

#[test]
fn profile_preparation_keeps_authored_shallow_corners() {
    let session = parse(
        r#"{
          "format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV","inputs":[],
          "recipe":"let x1: length = 5 mm\nlet x2: length = 4.8 mm\nlet x3: length = 4 mm\nlet y2: length = 1.4 mm\nlet y3: length = 3 mm\n"
        }"#,
    )
    .expect("session");
    let draft = parse(
        r#"{
          "do":"draft","style":"test","size":"M","pieces":[{
            "name":"panel","quantity":1,"start":["x1","zero"],
            "edges":[
              {"to":["x2","y2"],"width":"zero","corner":"miter"},
              {"to":["x3","y3"],"width":"zero","corner":"miter"},
              {"to":["zero","y3"],"width":"zero","corner":"miter"},
              {"to":["zero","zero"],"width":"zero","corner":"miter"},
              {"to":["x1","zero"],"width":"zero","corner":"miter"}
            ],
            "grain":[[["zero","zero"],["zero","y3"]]]
          }]
        }"#,
    )
    .expect("line-only draft");
    let mut running = Running::open(&session, MemoryRepository::new()).expect("open");
    running.step(&draft).expect("draw corners");
    let pattern = running.pattern().expect("pattern");
    let piece = pattern.pieces.first().expect("panel");
    let misleading_radius = piece.sampled_cut_radius().expect("polyline estimate");
    assert!((4_999.0..5_001.0).contains(&misleading_radius));

    let Value::Object(mut profile) = cutting_profile().to_value() else {
        panic!("profile object");
    };
    profile.insert(
        "parameters".to_owned(),
        parse(r#"[{"name":"min_knife_radius_mm","type":"f32","value":6,"state":"known"}]"#)
            .expect("radius parameter"),
    );
    let profile = Profile::from_value(&Value::Object(profile)).expect("knife profile");
    let checked = running
        .prepare_profile_draft(&profile, "dxf-aama-named", Limits::default(), 1)
        .expect("source-aware check");
    assert!(matches!(
        checked.outcome(),
        CandidateOutcome::Accepted { .. }
    ));
    assert_eq!(checked.into_drawing().as_ref(), Some(pattern));
}
