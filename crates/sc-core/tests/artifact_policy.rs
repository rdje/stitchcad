//! The observable decisions in release §8.
#![allow(clippy::expect_used)]
use sc_core::command::{
    evaluate_artifact_dependencies, ArtifactDependency, ArtifactDependencyError,
    ArtifactDisposition::{Badge, Block, Permit, Sidecar},
    ArtifactImpact::{Allowance, Closure, Grade, Label, Material, Measurement, Notch, Units},
    ArtifactInputState::{Assumed, Derived, Known, Preference, Unknown},
    ArtifactPolicy,
    ArtifactStage::{Draft, Preview, Production},
};
use std::collections::BTreeMap;

#[test]
fn each_unresolved_input_uses_the_row_for_the_requested_artifact_stage() {
    for (impact, expected) in [
        (Units, [Block, Block, Block]),
        (Allowance, [Badge, Sidecar, Block]),
        (Notch, [Badge, Sidecar, Block]),
        (Measurement, [Badge, Sidecar, Block]),
        (Material, [Badge, Badge, Block]),
        (Grade, [Badge, Sidecar, Block]),
        (Label, [Badge, Badge, Block]),
        (Closure, [Badge, Sidecar, Block]),
    ] {
        let actual = [Preview, Draft, Production]
            .map(|stage| ArtifactPolicy::evaluate(stage, Unknown(impact)).disposition());
        assert_eq!(actual, expected, "{impact:?}");
    }
}

#[test]
fn fixed_states_and_derived_values_keep_their_disposition_and_provenance() {
    for stage in [Preview, Draft, Production] {
        let known = ArtifactPolicy::evaluate(stage, Known);
        assert_eq!(known.disposition(), Permit);
        assert!(!known.preference_badge());
        let assumed = ArtifactPolicy::evaluate(stage, Assumed);
        assert_eq!(assumed.disposition(), Badge);
        assert!(!assumed.preference_badge());
        let preference = ArtifactPolicy::evaluate(stage, Preference);
        assert_eq!(preference.disposition(), Permit);
        assert!(preference.preference_badge());
        let units = ArtifactPolicy::evaluate(stage, Unknown(Units));
        let derived =
            ArtifactPolicy::evaluate(stage, Derived(&[known, preference, assumed, units]));
        assert_eq!(derived.disposition(), Block);
        assert!(derived.preference_badge());
    }
    let derived = ArtifactPolicy::evaluate(
        Draft,
        Derived(&[ArtifactPolicy::evaluate(Draft, Unknown(Notch))]),
    );
    assert_eq!(derived.disposition(), Sidecar);
}

#[test]
fn each_artifact_resolves_only_its_reachable_dependencies() {
    let input = |state| ArtifactDependency::Input(ArtifactPolicy::evaluate(Draft, state));
    let graph = BTreeMap::from([
        (
            "label-proof",
            ArtifactDependency::Derived(vec!["label", "reference"]),
        ),
        (
            "cut-shape",
            ArtifactDependency::Derived(vec!["notch", "reference"]),
        ),
        (
            "dxf-size",
            ArtifactDependency::Derived(vec!["cut-shape", "units"]),
        ),
        ("notch", input(Unknown(Notch))),
        ("label", input(Unknown(Label))),
        ("reference", input(Preference)),
        ("units", input(Unknown(Units))),
    ]);
    let mut resolved = Vec::new();
    let labels = evaluate_artifact_dependencies(&["label-proof", "reference"], |name| {
        resolved.push(*name);
        graph.get(name).cloned()
    })
    .expect("label dependencies");
    assert_eq!(resolved, ["label-proof", "label", "reference"]);
    assert_eq!(
        labels.get("label-proof").map(|policy| policy.disposition()),
        Some(Badge)
    );
    assert!(labels
        .get("label-proof")
        .is_some_and(|policy| policy.preference_badge()));
    assert!(!labels.contains_key("units"));
    assert!(!labels.contains_key("notch"));

    let cutting = evaluate_artifact_dependencies(&["dxf-size"], |name| graph.get(name).cloned())
        .expect("cutting dependencies");
    assert_eq!(
        cutting.get("cut-shape").map(|policy| policy.disposition()),
        Some(Sidecar)
    );
    assert_eq!(
        cutting.get("dxf-size").map(|policy| policy.disposition()),
        Some(Block)
    );
    assert!(!cutting.contains_key("label"));
}

#[test]
fn cycles_and_missing_inputs_fail_only_when_requested() {
    let graph = BTreeMap::from([
        (
            "valid",
            ArtifactDependency::Input(ArtifactPolicy::evaluate(Preview, Known)),
        ),
        ("left", ArtifactDependency::Derived(vec!["right"])),
        ("right", ArtifactDependency::Derived(vec!["left"])),
        ("broken", ArtifactDependency::Derived(vec!["missing"])),
    ]);
    let evaluate = |root| evaluate_artifact_dependencies(&[root], |name| graph.get(name).cloned());
    assert!(evaluate("valid").is_ok());
    assert_eq!(
        evaluate("left"),
        Err(ArtifactDependencyError::Cycle("left"))
    );
    assert_eq!(
        evaluate("broken"),
        Err(ArtifactDependencyError::Missing("missing"))
    );
}
