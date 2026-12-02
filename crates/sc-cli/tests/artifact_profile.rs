//! DXF requests bind only the declarations that select their output format.
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use sc_artifacts::{Flattening, Pattern};
use sc_cli::{DxfFieldResolution, DxfProfileInputs, Running};
use sc_core::command::{ArtifactDisposition, ArtifactStage, DxfTarget, ExportDxf};
use sc_core::ontology::{EntityId, SelectedProfilePin, SelectedProfilePinDefinition};
use sc_profiles::{Kind, ParamValue, Profile, Resolve, State};
use sc_store::{parse, MemoryRepository, Value};

fn profile() -> Profile {
    let file = parse(
        r#"{
            "profile_id": "factory-a", "schema_version": "2.0", "content_version": "1.3.0",
            "system": {"vendor": "Example", "product": "CAD", "version_range": ["13.x"]},
            "accepts": ["dxf-astm-num-r13", "plt"],
            "parameters": [
                {"name": "units", "type": "enum", "domain": ["mm", "cm"],
                 "state": "unknown", "default": "cm", "resolve": "ask_human"},
                {"name": "dxf_version_target", "type": "enum", "domain": ["r13"],
                 "state": "known", "value": "r13"},
                {"name": "cut_sew_swap", "type": "bool", "state": "known", "value": false},
                {"name": "hpgl_pens", "type": "pen_map", "state": "unknown",
                 "resolve": "ask_human", "artifact_effect": "blocks_all"}
            ],
            "constraints_ast": [],
            "composition": {"precedence": ["hard_restriction", "factory_override",
                                           "preference", "default"]}
        }"#,
    )
    .expect("authored profile JSON");
    Profile::from_value(&file).expect("valid profile")
}

fn request(target: DxfTarget, id: &str, schema: &str, content: &str) -> ExportDxf {
    let selected = SelectedProfilePin::new(SelectedProfilePinDefinition {
        profile_id: id.to_owned(),
        schema_version: schema.to_owned(),
        content_version: content.to_owned(),
    })
    .expect("explicit pin");
    ExportDxf::single_instance(
        EntityId::from_bits(1),
        target,
        selected,
        EntityId::from_bits(2),
    )
}

#[test]
fn dxf_binding_keeps_unknown_units_open_and_ignores_plotter_pens() {
    let profile = profile();
    let request = request(DxfTarget::AstmNumberedR13, "factory-a", "2.0", "1.3.0");
    let binding = DxfProfileInputs::bind(&request, &profile).expect("format declarations");
    assert_eq!(binding.units().state, State::Unknown);
    assert_eq!(binding.units().value, None);
    assert_eq!(
        binding.units().default,
        Some(ParamValue::Symbol("cm".into()))
    );
    assert_eq!(binding.units().resolve, Some(Resolve::AskHuman));
    assert_eq!(
        binding.version().value,
        Some(ParamValue::Symbol("r13".into()))
    );
    assert_eq!(binding.cut_sew_swap().value, Some(ParamValue::Bool(false)));
}

#[test]
fn dxf_binding_checks_each_exact_pin_label_and_target() {
    let profile = profile();
    for (field, id, schema, content) in [
        ("profile_id", "factory-b", "2.0", "1.3.0"),
        ("schema_version", "factory-a", "2", "1.3.0"),
        ("content_version", "factory-a", "2.0", "1.3.1"),
    ] {
        let request = request(DxfTarget::AstmNumberedR13, id, schema, content);
        let refusal = DxfProfileInputs::bind(&request, &profile).expect_err("pin mismatch");
        assert_eq!(refusal.code, "profile_pin_mismatch");
        assert_eq!(refusal.field, field);
    }
    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    let refusal = DxfProfileInputs::bind(&request, &profile).expect_err("target not admitted");
    assert_eq!(refusal.code, "profile_target_not_accepted");
    assert_eq!(refusal.field, "accepts");
}

#[test]
fn dxf_binding_requires_exactly_one_declaration_of_the_expected_kind() {
    let mut profile = profile();
    let request = request(DxfTarget::AstmNumberedR13, "factory-a", "2.0", "1.3.0");
    let mut units = profile.parameters.remove(0);
    let refusal = DxfProfileInputs::bind(&request, &profile).expect_err("units missing");
    assert_eq!(refusal.code, "profile_field_missing");
    assert_eq!(refusal.field, "parameters[units]");

    units.kind = Kind::Bool;
    profile.parameters.push(units.clone());
    let refusal = DxfProfileInputs::bind(&request, &profile).expect_err("units type mismatch");
    assert_eq!(refusal.code, "profile_type_mismatch");
    assert_eq!(refusal.field, "parameters[units].type");

    profile.parameters.push(units);
    let refusal = DxfProfileInputs::bind(&request, &profile).expect_err("units repeated");
    assert_eq!(refusal.code, "profile_parameter_repeated");
    assert_eq!(refusal.field, "parameters[units]");
}

#[test]
fn open_format_fields_block_with_their_own_resolution_paths() {
    let mut profile = profile();
    let version = &mut profile.parameters[1];
    version.state = State::Unknown;
    version.value = None;
    version.resolve = Some(Resolve::AskHuman);
    let swap = &mut profile.parameters[2];
    swap.state = State::Choice;
    swap.value = None;

    let request = request(DxfTarget::AstmNumberedR13, "factory-a", "2.0", "1.3.0");
    let binding = DxfProfileInputs::bind(&request, &profile).expect("format declarations");
    for stage in [
        ArtifactStage::Preview,
        ArtifactStage::Draft,
        ArtifactStage::Production,
    ] {
        let [units, version, swap] = binding.format_decisions(stage);
        assert_eq!(units.parameter.name, "units");
        assert_eq!(version.parameter.name, "dxf_version_target");
        assert_eq!(swap.parameter.name, "cut_sew_swap");
        for field in [units, version] {
            assert_eq!(field.policy.disposition(), ArtifactDisposition::Block);
            assert_eq!(
                field.resolution,
                Some(DxfFieldResolution::Observe(Resolve::AskHuman))
            );
            assert_eq!(field.parameter.value, None);
        }
        assert_eq!(swap.policy.disposition(), ArtifactDisposition::Block);
        assert_eq!(swap.resolution, Some(DxfFieldResolution::SolveChoice));
    }
}

#[test]
fn known_assumed_and_preference_fields_keep_their_own_policy() {
    let mut profile = profile();
    let units = &mut profile.parameters[0];
    units.state = State::Known;
    units.value = Some(ParamValue::Symbol("mm".into()));
    units.default = None;
    units.resolve = None;
    profile.parameters[1].state = State::Assumed;
    let swap = &mut profile.parameters[2];
    swap.state = State::Preference;
    swap.provenance = Some("Workshop print convention".into());

    let request = request(DxfTarget::AstmNumberedR13, "factory-a", "2.0", "1.3.0");
    let binding = DxfProfileInputs::bind(&request, &profile).expect("format declarations");
    let [units, version, swap] = binding.format_decisions(ArtifactStage::Draft);
    assert_eq!(units.policy.disposition(), ArtifactDisposition::Permit);
    assert_eq!(version.policy.disposition(), ArtifactDisposition::Badge);
    assert_eq!(swap.policy.disposition(), ArtifactDisposition::Permit);
    assert!(swap.policy.preference_badge());
    assert_eq!(
        swap.parameter.provenance.as_deref(),
        Some("Workshop print convention")
    );
    assert!([units, version, swap]
        .iter()
        .all(|field| field.resolution.is_none()));
}

const FLATTENING: Flattening = Flattening {
    bound: 100,
    achieved: 11,
};

fn skirt_drawing() -> Pattern {
    let session = parse(include_str!(
        "../../../conformance/reference-skirt/session.json"
    ))
    .expect("authored skirt session");
    let mut running = Running::open(&session, MemoryRepository::new()).expect("open session");
    let draft = session.as_object().expect("session object")["steps"]
        .as_list()
        .expect("session steps")
        .iter()
        .find(|step| {
            step.as_object()
                .and_then(|fields| fields.get("do"))
                .and_then(Value::as_text)
                == Some("draft")
        })
        .expect("draft step");
    running.step(draft).expect("draft skirt");
    running.pattern().expect("skirt drawing").clone()
}

fn named_profile() -> Profile {
    let mut profile = profile();
    profile.accepts.push("dxf-aama-named".into());
    let version = &mut profile.parameters[1];
    version.value = Some(ParamValue::Symbol("r12".into()));
    version.domain = vec![
        ParamValue::Symbol("r12".into()),
        ParamValue::Symbol("r13".into()),
    ];
    profile
}

#[test]
fn named_draft_uses_the_authored_mapping_and_records_visible_qualifiers() {
    let mut profile = named_profile();
    let units = &mut profile.parameters[0];
    units.state = State::Assumed;
    units.value = Some(ParamValue::Symbol("mm".into()));
    units.default = None;
    units.resolve = None;
    let swap = &mut profile.parameters[2];
    swap.state = State::Preference;
    swap.value = Some(ParamValue::Bool(true));
    swap.provenance = Some("Workshop mapping".into());
    let drawing = skirt_drawing();
    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    let artifact = DxfProfileInputs::bind(&request, &profile)
        .expect("profile fields")
        .write_named_draft(&drawing, FLATTENING)
        .expect("format-checked named draft");

    for text in [
        "DRAFT - UNAPPROVED",
        "Cut layer carries the sew boundary",
        "Factory profile format includes assumptions",
        "Factory profile format includes preferences",
    ] {
        assert!(artifact.text.contains(&format!("\n  1\n{text}\n")));
    }
    assert!(artifact.text.contains("\nAC1009\n"));
    let record = parse(&artifact.record).expect("canonical record");
    let root = record.as_object().expect("record object");
    assert_eq!(root["approval"].as_text(), Some("unapproved"));
    assert_eq!(
        root["axes"].as_object().expect("axes")["cut_sew_swap"].as_text(),
        Some("sew_as_1")
    );
    let format = root["factory_format"]
        .as_object()
        .expect("format provenance");
    assert_eq!(format["profile_id"].as_text(), Some("factory-a"));
    assert_eq!(format["content_version"].as_text(), Some("1.3.0"));
    let fields = format["fields"].as_object().expect("format closure");
    assert_eq!(
        fields.keys().map(String::as_str).collect::<Vec<_>>(),
        ["cut_sew_swap", "dxf_version_target", "units"]
    );
    assert_eq!(
        fields["units"].as_object().expect("unit policy")["disposition"].as_text(),
        Some("badge")
    );
    let swap = fields["cut_sew_swap"].as_object().expect("mapping policy");
    assert_eq!(swap["preference_badge"], Value::Bool(true));
    assert_eq!(swap["provenance"].as_text(), Some("Workshop mapping"));
    assert_eq!(swap["value"], Value::Bool(true));
}

#[test]
fn named_draft_refuses_unknown_units_and_incompatible_concrete_settings() {
    let drawing = skirt_drawing();
    let mut profile = named_profile();
    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    let write = |profile: &Profile| {
        DxfProfileInputs::bind(&request, profile)
            .expect("profile fields")
            .write_named_draft(&drawing, FLATTENING)
    };
    let refusal = write(&profile).expect_err("an offered unit does not resolve it");
    assert_eq!(refusal.code, "release_unknown_blocking");
    assert_eq!(refusal.field, "parameters[units].value");
    assert!(refusal.message.contains("ask a person"));

    let units = &mut profile.parameters[0];
    units.state = State::Known;
    units.default = None;
    units.resolve = None;
    units.value = Some(ParamValue::Symbol("cm".into()));
    let refusal = write(&profile).expect_err("centimetres are outside this writer");
    assert_eq!(refusal.code, "dialect_unregistered");
    assert_eq!(refusal.field, "parameters[units].value");

    profile.parameters[0].value = Some(ParamValue::Symbol("mm".into()));
    profile.parameters[1].value = Some(ParamValue::Symbol("r13".into()));
    let refusal = write(&profile).expect_err("R13 on an R12 request");
    assert_eq!(refusal.code, "dialect_unregistered");
    assert_eq!(refusal.field, "parameters[dxf_version_target].value");
}
