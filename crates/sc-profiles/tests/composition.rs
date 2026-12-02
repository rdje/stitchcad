//! Precedence and provenance through typed Factory Profile declarations.
#![allow(clippy::expect_used)]

use sc_profiles::{
    compose_parameter, CompositionConflict, CompositionError, Layer, LayerDeclaration, ParamValue,
    Parameter, Profile, State,
};
use sc_store::parse;

fn parameter(json: &str) -> Parameter {
    let profile = parse(&format!(
        r#"{{
          "profile_id":"workshop","schema_version":"2.0","content_version":"1.0.0",
          "system":{{"vendor":"example","product":"cutter","version_range":["1.x"]}},
          "accepts":["dxf-aama-named"],
          "parameters":[{json}],"constraints_ast":[],
          "composition":{{"precedence":["hard_restriction","factory_override","preference","default"]}}
        }}"#
    ))
    .expect("profile JSON");
    Profile::from_value(&profile)
        .expect("valid profile")
        .parameters
        .into_iter()
        .next()
        .expect("declared field")
}

fn source<'a>(layer: Layer, source: &'a str, parameter: &'a Parameter) -> LayerDeclaration<'a> {
    LayerDeclaration {
        layer,
        source,
        parameter,
    }
}

fn hard_units() -> Parameter {
    parameter(r#"{"name":"units","type":"enum","state":"choice","domain":["mm"]}"#)
}

fn factory_cm() -> Parameter {
    parameter(r#"{"name":"units","type":"enum","state":"known","domain":["mm","cm"],"value":"cm"}"#)
}

fn preference(value: &str) -> Parameter {
    parameter(&format!(
        r#"{{"name":"units","type":"enum","state":"preference","domain":["mm","cm"],
             "value":"{value}","provenance":"Workshop choice"}}"#
    ))
}

#[test]
fn each_layer_subset_has_the_same_precedence_in_either_input_order() {
    let hard = parameter(r#"{"name":"units","type":"enum","state":"choice","domain":["mm","cm"]}"#);
    let factory = factory_cm();
    let preferred = preference("mm");
    let default = preference("cm");
    let inputs = [
        source(Layer::HardRestriction, "design", &hard),
        source(Layer::FactoryOverride, "factory 1.0.0", &factory),
        source(Layer::Preference, "job", &preferred),
        source(Layer::Default, "house", &default),
    ];
    for mask in 0..(1 << inputs.len()) {
        let mut subset: Vec<_> = inputs
            .iter()
            .enumerate()
            .filter_map(|(index, input)| (mask & (1 << index) != 0).then_some(*input))
            .collect();
        let expected = subset
            .iter()
            .find(|input| input.layer != Layer::HardRestriction)
            .copied();
        let composed = compose_parameter(&subset).expect("compatible layers");
        subset.reverse();
        assert_eq!(compose_parameter(&subset).expect("reverse order"), composed);
        if let Some(result) = composed {
            assert_eq!(result.selected, expected);
            assert_eq!(result.restrictions.len(), usize::from(mask & 1 != 0));
            assert_eq!(
                result.effective_declaration().as_ref(),
                expected.map(|input| input.parameter)
            );
            assert_eq!(
                result.overridden.len(),
                subset.len() - result.restrictions.len() - usize::from(expected.is_some())
            );
        } else {
            assert_eq!(mask, 0);
        }
    }
}

#[test]
fn a_fixed_factory_value_outside_the_hard_domain_reports_both_sources() {
    let hard = hard_units();
    let factory = factory_cm();
    let lower = preference("mm");
    let inputs = [
        source(Layer::Preference, "job", &lower),
        source(Layer::FactoryOverride, "factory 1.0.0", &factory),
        source(Layer::HardRestriction, "design unit requirement", &hard),
    ];
    let error = compose_parameter(&inputs).expect_err("fixed value conflicts");
    let text = error.to_string();
    assert!(text.contains("parameters[units]"));
    assert!(text.contains("design unit requirement"));
    assert!(text.contains("factory 1.0.0"));
    assert_eq!(
        error,
        CompositionError::Conflict {
            reason: CompositionConflict::FactoryValueExcluded,
            inputs: vec![inputs[2], inputs[1]],
        }
    );
}

#[test]
fn an_open_factory_field_keeps_its_observation_and_narrows_the_domain() {
    let hard = hard_units();
    let factory = parameter(
        r#"{"name":"units","type":"enum","state":"unknown","domain":["cm","mm"],"default":"cm",
            "resolve":"ask_human","artifact_effect":"blocks_all"}"#,
    );
    let lower = preference("mm");
    let observed = source(Layer::FactoryOverride, "factory observation", &factory);
    let job = source(Layer::Preference, "job", &lower);
    let result = compose_parameter(&[
        job,
        observed,
        source(Layer::HardRestriction, "design", &hard),
    ])
    .expect("compatible domain")
    .expect("composed field");
    assert_eq!(result.selected, Some(observed));
    assert_eq!(result.overridden, [job]);
    let effective = result.effective_declaration().expect("open declaration");
    assert_eq!(effective.state, State::Unknown);
    assert_eq!(effective.value, None);
    assert_eq!(effective.default, None);
    assert_eq!(effective.resolve, factory.resolve);
    assert_eq!(effective.artifact_effect, factory.artifact_effect);
    assert_eq!(effective.domain, [ParamValue::Symbol("mm".into())]);
    assert_eq!(factory.default, Some(ParamValue::Symbol("cm".into())));
}

#[test]
fn equal_rank_conflicts_keep_both_sources_and_restrictions_filter_weak_values() {
    let hard = hard_units();
    let mm = preference("mm");
    let cm = preference("cm");
    let first = source(Layer::Preference, "first", &mm);
    let second = source(Layer::Preference, "second", &cm);
    let limit = source(Layer::HardRestriction, "design", &hard);
    assert_eq!(
        compose_parameter(&[second, first]).expect_err("same precedence"),
        CompositionError::Conflict {
            reason: CompositionConflict::EqualPrecedence,
            inputs: vec![first, second],
        }
    );
    let result = compose_parameter(&[second, limit, first])
        .expect("the hard restriction excludes a preference")
        .expect("field remains available");
    assert_eq!(result.selected, Some(first));
    assert_eq!(result.excluded, [second]);
}

#[test]
fn three_individually_compatible_pairs_can_form_an_empty_hard_domain() {
    let version = |values| {
        parameter(&format!(
            r#"{{"name":"dxf_version_target","type":"enum","state":"choice","domain":{values}}}"#
        ))
    };
    let a = version(r#"["r12","r13"]"#);
    let b = version(r#"["r13","r2000"]"#);
    let c = version(r#"["r12","r2000"]"#);
    let a = source(Layer::HardRestriction, "design", &a);
    let b = source(Layer::HardRestriction, "format", &b);
    let c = source(Layer::HardRestriction, "job", &c);
    for pair in [[a, b], [a, c], [b, c]] {
        assert!(compose_parameter(&pair).is_ok());
    }
    assert_eq!(
        compose_parameter(&[c, a, b]).expect_err("three-way empty domain"),
        CompositionError::Conflict {
            reason: CompositionConflict::EmptyDomain,
            inputs: vec![a, b, c],
        }
    );
}

#[test]
fn a_default_cannot_claim_a_known_value() {
    let factory = factory_cm();
    let input = source(Layer::Default, "unverified file", &factory);
    let error = compose_parameter(&[input]).expect_err("invalid default state");
    assert!(matches!(error, CompositionError::Invalid { input: raw, .. } if raw == input));
    assert!(error.to_string().contains("preference with provenance"));
}

#[test]
fn losing_the_factory_preference_keeps_its_capability_domain() {
    let hard = parameter(
        r#"{"name":"dxf_version_target","type":"enum","state":"choice","domain":["r12","r13"]}"#,
    );
    let factory = parameter(
        r#"{"name":"dxf_version_target","type":"enum","state":"preference",
            "domain":["r13","r2000"],"value":"r2000","provenance":"Factory setup"}"#,
    );
    let prefer = |value| {
        parameter(&format!(
            r#"{{"name":"dxf_version_target","type":"enum","state":"preference",
                 "domain":["r12","r13","r2000"],"value":"{value}","provenance":"Job setting"}}"#
        ))
    };
    let job = prefer("r12");
    let house = prefer("r13");
    let hard = source(Layer::HardRestriction, "design", &hard);
    let factory = source(Layer::FactoryOverride, "factory", &factory);
    let job = source(Layer::Preference, "job", &job);
    let house = source(Layer::Default, "house", &house);
    let result = compose_parameter(&[house, job, factory, hard])
        .expect("common r13 support")
        .expect("field");
    assert_eq!(result.selected, Some(house));
    assert_eq!(result.excluded, [factory, job]);
    assert_eq!(
        result
            .effective_declaration()
            .expect("r13 selection")
            .domain,
        [ParamValue::Symbol("r13".into())]
    );
}

#[test]
fn a_structured_restriction_preserves_the_field_shape_and_open_state() {
    let restriction = parameter(
        r#"{"name":"shrinkage_xy_pct","type":"vec2f","state":"known","value":[1,0],
            "transformation_stage":"post_grade_pre_export"}"#,
    );
    let factory = parameter(
        r#"{"name":"shrinkage_xy_pct","type":"vec2f","state":"unknown","default":[2,1],
            "resolve":"ask_human","transformation_stage":"post_grade_pre_export"}"#,
    );
    let inputs = [
        source(Layer::HardRestriction, "job treatment", &restriction),
        source(Layer::FactoryOverride, "factory", &factory),
    ];
    let result = compose_parameter(&inputs)
        .expect("valid sources")
        .expect("material field");
    assert_eq!(
        result.allowed.as_deref(),
        restriction.value.as_ref().map(std::slice::from_ref)
    );
    let effective = result.effective_declaration().expect("open factory field");
    assert_eq!(effective.state, State::Unknown);
    assert_eq!(effective.value, None);
    assert_eq!(effective.default, None);
    assert_eq!(Parameter::from_value(&effective.to_value()), Ok(effective));
}
