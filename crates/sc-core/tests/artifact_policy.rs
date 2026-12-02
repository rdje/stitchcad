//! The observable decisions in release §8.
use sc_core::command::{
    ArtifactDisposition::{Badge, Block, Permit, Sidecar},
    ArtifactImpact::{Allowance, Closure, Grade, Label, Material, Measurement, Notch, Units},
    ArtifactInputState::{Assumed, Derived, Known, Preference, Unknown},
    ArtifactPolicy,
    ArtifactStage::{Draft, Preview, Production},
};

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
