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
