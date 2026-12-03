//! DXF requests bind only the declarations that select their output format.
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use sc_artifacts::{DxfArtifact, Flattening, Mark, MarkKind, Pattern};
use sc_cli::{DxfFieldResolution, DxfProfileInputs, Running};
use sc_core::command::{ArtifactDisposition, ArtifactStage, DxfTarget, ExportDxf};
use sc_core::ontology::{
    EntityId, ProfileParameterRef, SelectedProfilePin, SelectedProfilePinDefinition,
};
use sc_profiles::{Kind, ParamValue, Profile, Resolve, State};
use sc_store::{parse, FilePath, MemoryRepository, Project, ProjectStore, Repository, Value};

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
    drafted_skirt(MemoryRepository::new())
        .pattern()
        .expect("skirt drawing")
        .clone()
}

fn drafted_skirt<R: Repository>(repository: R) -> Running<R> {
    let session = parse(include_str!(
        "../../../conformance/reference-skirt/session.json"
    ))
    .expect("authored skirt session");
    let mut running = Running::open(&session, repository).expect("open session");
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
    running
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
        "Factory profile includes assumptions",
        "Factory profile includes preferences",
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

fn with_saved_profile(profile: &Profile) -> MemoryRepository {
    let (mut store, _) = ProjectStore::open(MemoryRepository::new()).expect("project store");
    let mut project = Project::new();
    project
        .set_file(
            FilePath::new("profiles/factory-a.json").expect("profile path"),
            profile.to_value().to_text(),
        )
        .expect("profile staged");
    store.save(&project).expect("saved profile");
    store.into_repository()
}

fn with_parameter(profile: &Profile, parameter: Value) -> Profile {
    let mut file = profile
        .to_value()
        .as_object()
        .expect("profile object")
        .clone();
    let mut parameters = file["parameters"]
        .as_list()
        .expect("profile parameters")
        .to_vec();
    parameters.push(parameter);
    file.insert("parameters".to_owned(), Value::List(parameters));
    Profile::from_value(&Value::Object(file)).expect("updated profile")
}

fn draft_export_step() -> Value {
    parse(
        r#"{
        "do":"export_pattern", "format":"profile_dxf_draft", "path":"exports/factory.dxf",
        "factory_profile": {
            "path":"profiles/factory-a.json", "profile_id":"factory-a",
            "schema_version":"2.0", "content_version":"1.3.0"
        }
    }"#,
    )
    .expect("named DXF draft export")
}

#[test]
fn session_saves_the_scoped_geometry_and_selected_format_candidate() {
    let mut profile = named_profile();
    let units = &mut profile.parameters[0];
    units.state = State::Choice;
    units.domain.reverse();
    units.default = None;
    units.resolve = None;
    let profile = with_parameter(
        &profile,
        parse(r#"{"name":"max_cutting_width_mm","type":"f32","state":"choice","domain":[1,1520]}"#)
            .expect("width choice"),
    );
    let mut repository = with_saved_profile(&profile);
    let digest;
    {
        let mut running = drafted_skirt(&mut repository);
        let revision = running.revision();
        let exported = running
            .step(&draft_export_step())
            .expect("profile draft checked and written");
        digest = exported.as_object().expect("transcript")["result"]
            .as_text()
            .expect("digest")
            .to_owned();
        assert_eq!(running.revision(), revision);
        assert!(running.has_file("exports/factory.dxf"));
        assert!(running.has_file("exports/factory.dxf.record.json"));
        running
            .step(&parse(r#"{"do":"save"}"#).expect("save step"))
            .expect("save both files");
    }
    let (mut store, _) = ProjectStore::open(repository).expect("reopen store");
    let project = store.load().expect("saved project").project;
    let file = |path| {
        project
            .file(&FilePath::new(path).expect("export path"))
            .expect("saved file")
    };
    assert_eq!(sc_store::sha256_hex(file("exports/factory.dxf")), digest);
    let record =
        parse(std::str::from_utf8(file("exports/factory.dxf.record.json")).expect("record text"))
            .expect("saved record");
    let record = record.as_object().expect("record object");
    let format = record["factory_format"]
        .as_object()
        .expect("recorded format");
    let fields = format["fields"].as_object().expect("format fields");
    let units = fields["units"].as_object().expect("selected unit");
    assert_eq!(units["value"].as_text(), Some("mm"));
    assert_eq!(units["disposition"].as_text(), Some("permit"));
    let candidate = record["factory_candidate_fields"]
        .as_object()
        .expect("geometry fields");
    assert_eq!(
        candidate.keys().map(String::as_str).collect::<Vec<_>>(),
        ["max_cutting_width_mm"]
    );
    let width = candidate["max_cutting_width_mm"]
        .as_object()
        .expect("checked width");
    assert_eq!(width["value"].as_text(), Some("1520"));
    assert_eq!(width["disposition"].as_text(), Some("permit"));
}

#[test]
fn session_writes_neither_file_when_profile_units_are_open() {
    let mut running = drafted_skirt(with_saved_profile(&named_profile()));
    let refusal = running
        .step(&draft_export_step())
        .expect_err("units need observation")
        .to_value();
    let diagnostic = refusal.as_object().expect("profile diagnostic");
    assert_eq!(
        diagnostic["failed"].as_text(),
        Some("release_unknown_blocking")
    );
    assert!(diagnostic["message"]
        .as_text()
        .expect("field and resolution")
        .contains("parameters[units] needs a recorded human observation"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

#[test]
fn an_invalid_record_path_never_stages_the_dxf_alone() {
    let mut running = drafted_skirt(MemoryRepository::new());
    let path = "a".repeat(1024);
    let step = parse(&format!(
        r#"{{"do":"export_pattern","format":"dxf","semantics":"cut_as_1","path":"{path}"}}"#
    ))
    .expect("legacy DXF export");
    let refusal = running
        .step(&step)
        .expect_err("record path exceeds the project limit");
    assert!(
        refusal.to_value().as_object().expect("diagnostic")["message"]
            .as_text()
            .expect("message")
            .contains("longer than 1024 bytes")
    );
    assert!(!running.has_file(&path));
}

fn open_notch_profile(effect: &str) -> Profile {
    let mut profile = named_profile();
    let units = &mut profile.parameters[0];
    units.state = State::Known;
    units.value = Some(ParamValue::Symbol("mm".into()));
    units.default = None;
    units.resolve = None;
    with_parameter(
        &profile,
        parse(&format!(
            r#"{{
        "name":"notch_geometry", "type":"notch_spec", "state":"unknown",
        "default":{{"code":"V", "depth_mm":5, "sample_mm":3}},
        "resolve":"ask_human", "artifact_effect":"{effect}"
    }}"#
        ))
        .expect("open notch declaration"),
    )
}

#[test]
fn an_open_notch_omits_only_its_strokes_and_records_the_affected_pieces() {
    let profile = open_notch_profile("blocks_release");
    let mut running = drafted_skirt(with_saved_profile(&profile));
    running
        .step(&draft_export_step())
        .expect("session draft with sidecar");
    assert!(running.has_file("exports/factory.dxf"));
    assert!(running.has_file("exports/factory.dxf.record.json"));

    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    let binding = DxfProfileInputs::bind(&request, &profile).expect("profile fields");
    let mut drawing = skirt_drawing();
    let notch_count = drawing
        .pieces
        .iter()
        .flat_map(|piece| &piece.marks)
        .filter(|mark| matches!(mark.kind, MarkKind::VNotch | MarkKind::SlitNotch))
        .count();
    assert!(notch_count > 0);
    let piece = drawing.pieces.first_mut().expect("a drafted piece");
    piece.marks.push(Mark {
        kind: MarkKind::Drill,
        at: piece.grain.from,
        toward: piece.grain.to,
    });
    let artifact = binding
        .write_named_draft(&drawing, FLATTENING)
        .expect("draft with sidecar");
    assert!(!artifact.text.contains("\n  0\nLINE\n  8\nNOTCH\n"));
    assert!(artifact.text.contains("\n  0\nPOLYLINE\n  8\nDRILL\n"));
    assert!(artifact
        .text
        .contains("Unresolved notches omitted - see draft record"));

    let record = parse(&artifact.record).expect("draft record");
    let fields = record.as_object().expect("record object")["factory_unresolved_fields"]
        .as_list()
        .expect("unresolved field list");
    assert_eq!(fields.len(), 1);
    let notch = fields[0].as_object().expect("notch sidecar");
    assert_eq!(notch["field"].as_text(), Some("parameters[notch_geometry]"));
    assert_eq!(notch["state"].as_text(), Some("unknown"));
    assert_eq!(notch["resolve"].as_text(), Some("ask_human"));
    assert_eq!(notch["disposition"].as_text(), Some("sidecar"));
    assert_eq!(notch["effect"].as_text(), Some("notch_strokes_omitted"));
    assert!(!notch.contains_key("default"));
    let total: i64 = notch["affected_pieces"]
        .as_list()
        .expect("affected pieces")
        .iter()
        .map(|piece| {
            piece.as_object().expect("piece")["marks_omitted"]
                .as_int()
                .expect("count")
        })
        .sum();
    assert_eq!(total, i64::try_from(notch_count).expect("fixture count"));
}

#[test]
fn a_profile_can_block_open_notches_only_when_this_drawing_uses_them() {
    let profile = open_notch_profile("blocks_all");
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let refusal = running
        .step(&draft_export_step())
        .expect_err("used open notch blocks")
        .to_value();
    let fields = refusal.as_object().expect("diagnostic");
    assert_eq!(fields["failed"].as_text(), Some("release_unknown_blocking"));
    assert!(fields["message"]
        .as_text()
        .expect("reason")
        .contains("parameters[notch_geometry].value"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));

    let mut drawing = running
        .pattern()
        .expect("original drawing retained")
        .clone();
    for piece in &mut drawing.pieces {
        piece.marks.retain(|mark| mark.kind == MarkKind::Drill);
    }
    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    let artifact = DxfProfileInputs::bind(&request, &profile)
        .expect("profile fields")
        .write_named_draft(&drawing, FLATTENING)
        .expect("no notch depends on this field");
    assert!(!artifact.record.contains("factory_unresolved_fields"));
    assert!(!artifact.text.contains("Unresolved notches omitted"));
}

fn with_open_allowance(profile: &Profile, effect: &str) -> Profile {
    with_parameter(
        profile,
        parse(&format!(
            r#"{{
        "name":"seam_allowance_policy", "type":"enum", "domain":["included", "excluded"],
        "state":"unknown", "default":"included", "resolve":"ask_human", "artifact_effect":"{effect}"
    }}"#
        ))
        .expect("open allowance declaration"),
    )
}

#[test]
fn an_open_allowance_keeps_only_the_sew_boundary_in_its_selected_layer() {
    let mut profile = with_open_allowance(&open_notch_profile("blocks_all"), "blocks_release");
    let mut running = drafted_skirt(with_saved_profile(&profile));
    running
        .step(&draft_export_step())
        .expect("a draft omitting cut notches has only the allowance dependency");
    assert!(running.has_file("exports/factory.dxf"));
    assert!(running.has_file("exports/factory.dxf.record.json"));

    let drawing = running.pattern().expect("current drawing");
    profile
        .parameters
        .retain(|field| field.name != "notch_geometry");
    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    for (swap, sew_layer, omitted_layer) in [(false, "DRAW", "CUT"), (true, "CUT", "DRAW")] {
        profile.parameters[2].value = Some(ParamValue::Bool(swap));
        let artifact = DxfProfileInputs::bind(&request, &profile)
            .expect("bound draft")
            .write_named_draft(drawing, FLATTENING)
            .expect("allowance sidecar");
        assert!(artifact
            .text
            .contains(&format!("\n  0\nPOLYLINE\n  8\n{sew_layer}\n")));
        assert!(!artifact
            .text
            .contains(&format!("\n  0\nPOLYLINE\n  8\n{omitted_layer}\n")));
        assert!(!artifact.text.contains("\n  0\nLINE\n  8\nNOTCH\n"));
        assert!(artifact
            .text
            .contains("Cut boundary omitted - allowance ownership is open"));

        let record = parse(&artifact.record).expect("draft record");
        let root = record.as_object().expect("object");
        assert_eq!(
            root["axes"].as_object().expect("axes")["seam_allowance_policy"],
            Value::Null
        );
        let fields = root["factory_unresolved_fields"]
            .as_list()
            .expect("open fields");
        assert_eq!(fields.len(), 1);
        let allowance = fields[0].as_object().expect("allowance effect");
        assert_eq!(
            allowance["field"].as_text(),
            Some("parameters[seam_allowance_policy]")
        );
        assert_eq!(allowance["resolve"].as_text(), Some("ask_human"));
        assert_eq!(allowance["disposition"].as_text(), Some("sidecar"));
        assert_eq!(
            allowance["effect"].as_text(),
            Some("cut_boundary_and_notch_strokes_omitted")
        );
        assert_eq!(
            allowance["affected_pieces"]
                .as_list()
                .expect("affected pieces")
                .len(),
            drawing.pieces.len()
        );
        assert!(!allowance.contains_key("default"));
    }
}

#[test]
fn an_explicit_allowance_block_refuses_the_named_draft_pair() {
    let profile = with_open_allowance(&open_notch_profile("blocks_release"), "blocks_all");
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let refusal = running
        .step(&draft_export_step())
        .expect_err("allowance blocks")
        .to_value();
    let diagnostic = refusal.as_object().expect("diagnostic");
    assert_eq!(
        diagnostic["failed"].as_text(),
        Some("release_unknown_blocking")
    );
    assert!(diagnostic["message"]
        .as_text()
        .expect("field and resolution")
        .contains("parameters[seam_allowance_policy].value"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

fn saved_profile_draft(profile: &Profile) -> DxfArtifact {
    saved_profile_export(profile, &draft_export_step())
}

fn saved_profile_export(profile: &Profile, export: &Value) -> DxfArtifact {
    let mut repository = with_saved_profile(profile);
    {
        let mut running = drafted_skirt(&mut repository);
        let before = running.pattern().expect("session drawing").clone();
        running.step(export).expect("named profile draft");
        assert_eq!(running.pattern(), Some(&before));
        running
            .step(&parse(r#"{"do":"save"}"#).expect("save step"))
            .expect("save draft");
    }
    let (mut store, _) = ProjectStore::open(repository).expect("saved store");
    let project = store.load().expect("saved project").project;
    let read = |path| {
        let path = FilePath::new(path).expect("draft path");
        let bytes = project.file(&path).expect("saved draft file");
        std::str::from_utf8(bytes).expect("draft text").to_owned()
    };
    assert_eq!(
        read("profiles/factory-a.json"),
        profile.to_value().to_text()
    );
    DxfArtifact {
        text: read("exports/factory.dxf"),
        record: read("exports/factory.dxf.record.json"),
    }
}

#[test]
fn a_profile_can_leave_allowance_generation_downstream() {
    let mut profile = open_notch_profile("blocks_release");
    profile
        .parameters
        .retain(|field| field.name != "notch_geometry");
    profile.parameters[2].value = Some(ParamValue::Bool(true));
    let mut profile = with_parameter(
        &profile,
        parse(
            r#"{
      "name":"seam_allowance_policy", "type":"enum", "domain":["included", "excluded"],
      "state":"known", "value":"excluded"
    }"#,
        )
        .expect("downstream allowance declaration"),
    );

    let artifact = saved_profile_draft(&profile);
    let record = parse(&artifact.record).expect("draft record");
    let root = record.as_object().expect("object");
    assert_eq!(
        root["axes"].as_object().expect("axes")["seam_allowance_policy"].as_text(),
        Some("generated_downstream")
    );
    assert!(artifact.text.contains("\n  0\nPOLYLINE\n  8\nCUT\n"));
    assert!(!artifact.text.contains("\n  0\nPOLYLINE\n  8\nDRAW\n"));
    assert!(!artifact.text.contains("\n  0\nLINE\n  8\nNOTCH\n"));

    let allowance = profile
        .parameters
        .iter_mut()
        .find(|field| field.name == "seam_allowance_policy")
        .expect("allowance field");
    allowance.value = Some(ParamValue::Symbol("included".into()));
    let included = saved_profile_draft(&profile);
    assert!(included.text.contains("\n  0\nPOLYLINE\n  8\nCUT\n"));
    assert!(included.text.contains("\n  0\nPOLYLINE\n  8\nDRAW\n"));
    assert!(included.text.contains("\n  0\nLINE\n  8\nNOTCH\n"));
    assert!(included.record.contains("included_in_contour"));
}

#[test]
fn downstream_allowance_retries_a_layer_choice_and_leaves_unused_notches_open() {
    let mut profile = open_notch_profile("blocks_all");
    let swap = &mut profile.parameters[2];
    swap.state = State::Preference;
    swap.provenance = Some("Workshop mapping".into());
    let profile = with_parameter(
        &profile,
        parse(
            r#"{
      "name":"seam_allowance_policy", "type":"enum", "domain":["included", "excluded"],
      "state":"assumed", "value":"excluded"
    }"#,
        )
        .expect("assumed downstream allowance"),
    );

    let artifact = saved_profile_draft(&profile);
    assert!(artifact
        .text
        .contains("Seam allowance generated downstream"));
    assert!(artifact
        .text
        .contains("Factory profile includes assumptions"));
    assert!(artifact
        .text
        .contains("Factory profile includes preferences"));
    let record = parse(&artifact.record).expect("draft record");
    let root = record.as_object().expect("object");
    assert!(!root.contains_key("factory_unresolved_fields"));
    let fields = root["factory_format"].as_object().expect("format")["fields"]
        .as_object()
        .expect("fields");
    let allowance = fields["seam_allowance_policy"]
        .as_object()
        .expect("allowance");
    assert_eq!(allowance["value"].as_text(), Some("excluded"));
    assert_eq!(allowance["disposition"].as_text(), Some("badge"));
    let swap = fields["cut_sew_swap"].as_object().expect("layer mapping");
    assert_eq!(swap["value"], Value::Bool(true));
    assert_eq!(swap["preferred_value"], Value::Bool(false));
    assert_eq!(swap["provenance"].as_text(), Some("Workshop mapping"));
}

#[test]
fn downstream_allowance_refuses_an_explicit_cut_boundary_mapping() {
    let mut profile = open_notch_profile("blocks_release");
    profile
        .parameters
        .retain(|field| field.name != "notch_geometry");
    let profile = with_parameter(
        &profile,
        parse(
            r#"{
      "name":"seam_allowance_policy", "type":"enum", "domain":["included", "excluded"],
      "state":"known", "value":"excluded"
    }"#,
        )
        .expect("incompatible allowance"),
    );
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let refusal = running
        .step(&draft_export_step())
        .expect_err("downstream needs sew-as-cut")
        .to_value();
    let diagnostic = refusal.as_object().expect("diagnostic");
    assert_eq!(diagnostic["failed"].as_text(), Some("dialect_unregistered"));
    let reason = diagnostic["message"]
        .as_text()
        .expect("field and resolution");
    assert!(reason.contains("parameters[seam_allowance_policy].value"));
    assert!(reason.contains("cut_sew_swap"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

fn notch_strokes_mm(dxf: &str) -> Vec<[[f64; 2]; 2]> {
    dxf.split("\n  0\nLINE\n  8\nNOTCH\n")
        .skip(1)
        .map(|stroke| {
            let group: Vec<_> = stroke.lines().take(12).collect();
            let coordinate = |at: usize| group[at].parse::<f64>().expect("DXF coordinate");
            [
                [coordinate(1), coordinate(3)],
                [coordinate(7), coordinate(9)],
            ]
        })
        .collect()
}

fn bound_dxf_fixture() -> (Value, Value, Profile) {
    let session = parse(
        r#"{"format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV","inputs":[],
      "recipe":"let w: length = 90 mm\nlet h: length = 60 mm\nlet a: length = 10 mm\n"}"#,
    )
    .expect("panel session");
    let draft = parse(
        r#"{"do":"draft","style":"panel","size":"M","pieces":[{
      "name":"panel","quantity":1,"start":["zero","zero"],
      "edges":[{"name":"bottom","to":["w","zero"],"width":"a","corner":"miter"},
               {"to":["w","h"],"width":"a","corner":"miter"},
               {"to":["zero","h"],"width":"a","corner":"miter"},
               {"to":["zero","zero"],"width":"a","corner":"miter"}],
      "grain":[[["a","a"],["a","h"]]],
      "notches":[{"name":"legacy","edge":"bottom","at":"1/4","depth":"a"},
        {"name":"bound","edge":"bottom","at":"1/2","profile_bindings":{
          "style":"00000000000000000000000001",
          "sample":{"depth":"00000000000000000000000002","width":"00000000000000000000000002"},
          "production":{"depth":"00000000000000000000000001","width":"00000000000000000000000001"},
          "encoding":"00000000000000000000000003"
        }}]
    }]}"#,
    )
    .expect("drawing with one mark of each kind");
    let mut base = resolved_notch_profile("V", "5");
    let profile_geometry = base
        .parameters
        .iter_mut()
        .find(|field| field.name == "notch_geometry")
        .expect("production field");
    let Some(ParamValue::Notch(geometry)) = &mut profile_geometry.value else {
        unreachable!("compound geometry");
    };
    geometry.width_mm = Some(sc_constraints::Rational::int(4));
    let base = with_parameter(&base, parse(r#"{"name":"notch_encoding","type":"enum","domain":["drawn_geometry"],"state":"known","value":"drawn_geometry"}"#).expect("encoding"));
    (session, draft, base)
}

fn with_bound_sample(base: &Profile, sample: &str) -> Profile {
    let mut profile = with_parameter(base, parse(sample).expect("sample geometry"));
    profile.logical_bindings = [
        (1, "notch_geometry"),
        (2, "sample_notch_geometry"),
        (3, "notch_encoding"),
    ]
    .into_iter()
    .map(|(bits, name)| {
        (
            ProfileParameterRef::new(EntityId::from_bits(bits)),
            name.to_owned(),
        )
    })
    .collect();
    profile
}

#[test]
fn named_draft_prepares_bound_notches_without_replacing_authored_marks() {
    let (session, draft, base) = bound_dxf_fixture();
    for (context, open, dimensions, refusal) in [
        (Some("sample"), false, &[(5.0, 4.0), (2.0, 3.0)][..], None),
        (
            Some("production"),
            true,
            &[(5.0, 4.0), (5.0, 4.0)][..],
            None,
        ),
        (Some("sample"), true, &[(5.0, 4.0)][..], None),
        (None, false, &[][..], Some("profile_notch_context_required")),
    ] {
        let sample = if open {
            r#"{"name":"sample_notch_geometry","type":"notch_spec","state":"unknown","resolve":"ask_human"}"#
        } else {
            r#"{"name":"sample_notch_geometry","type":"notch_spec","state":"known","value":{"code":"V","depth_mm":2,"width_mm":3,"sample_mm":2}}"#
        };
        let profile = with_bound_sample(&base, sample);
        let mut repository = with_saved_profile(&profile);
        let Value::Object(mut export) = draft_export_step() else {
            unreachable!("export object")
        };
        if let Some(context) = context {
            let Some(Value::Object(pin)) = export.get_mut("factory_profile") else {
                unreachable!("profile pin")
            };
            pin.insert("notch_context".to_owned(), Value::Text(context.to_owned()));
        }
        let mut running = Running::open(&session, &mut repository).expect("open");
        running.step(&draft).expect("drafts the two marks");
        let result = running.step(&Value::Object(export));
        if let Some(code) = refusal {
            let failure = result.expect_err("requires explicit dimensions").to_value();
            assert_eq!(
                failure.as_object().expect("refusal")["failed"].as_text(),
                Some(code)
            );
            assert!(!running.has_file("exports/factory.dxf"));
            assert!(!running.has_file("exports/factory.dxf.record.json"));
            continue;
        }
        result.expect("draft exports");
        running
            .step(&parse(r#"{"do":"save"}"#).expect("save step"))
            .expect("save both files");
        drop(running);
        let (mut store, _) = ProjectStore::open(repository).expect("reopen store");
        let project = store.load().expect("saved project").project;
        let file = |path| {
            std::str::from_utf8(
                project
                    .file(&FilePath::new(path).expect("path"))
                    .expect("artifact"),
            )
            .expect("text")
        };
        let dxf = file("exports/factory.dxf");
        let strokes = notch_strokes_mm(dxf);
        let (pairs, remainder) = strokes.as_chunks::<2>();
        assert!(remainder.is_empty());
        assert_eq!(pairs.len(), dimensions.len());
        for (pair, &(depth, width)) in pairs.iter().zip(dimensions) {
            let [left, tip] = pair[0];
            let [right, same_tip] = pair[1];
            assert_eq!(tip, same_tip);
            assert!((tip[1] - left[1] - depth).abs() <= 0.001);
            assert!(((left[0] - right[0]).abs() - width).abs() <= 0.001);
        }
        let omitted = open && context == Some("sample");
        assert_eq!(dxf.contains("Unresolved notches omitted"), omitted);
        assert!(dxf.contains("DRAFT - UNAPPROVED"));
        let record = parse(file("exports/factory.dxf.record.json")).expect("companion");
        let logical = record.as_object().expect("record")["factory_logical_notches"]
            .as_object()
            .expect("bound record");
        assert_eq!(logical["context"].as_text(), context);
        let item = logical["entries"].as_list().expect("bindings")[0]
            .as_object()
            .expect("bound mark");
        assert_eq!(item["drawn"], Value::Bool(!omitted));
        if omitted {
            let fields = item["fields"].as_object().expect("used roles");
            let depth = fields["notch.sample.depth"]
                .as_object()
                .expect("sample depth");
            assert_eq!(
                depth["decision"].as_object().expect("decision")["disposition"].as_text(),
                Some("sidecar")
            );
        }
    }
}

#[test]
fn named_draft_composes_layers_for_the_bound_notch_roles_it_uses() {
    let (session, draft, base) = bound_dxf_fixture();
    let profile = with_bound_sample(
        &base,
        r#"{"name":"sample_notch_geometry","type":"notch_spec",
      "state":"preference","provenance":"Factory sample option",
      "value":{"code":"V","depth_mm":2,"width_mm":3,"sample_mm":2}}"#,
    );
    for (context, depth) in [("sample", 6.25), ("production", 5.0)] {
        let mut repository = with_saved_profile(&profile);
        let Value::Object(mut export) = draft_with_layers(
            r#"[
          {"layer":"hard_restriction","source":"sample tool",
           "parameter":{"name":"sample_notch_geometry","type":"notch_spec","state":"known",
             "value":{"code":"V","depth_mm":"6.25","width_mm":4,"sample_mm":3}}},
          {"layer":"preference","source":"sample job",
           "parameter":{"name":"sample_notch_geometry","type":"notch_spec","state":"preference",
             "value":{"code":"V","depth_mm":"6.25","width_mm":4,"sample_mm":3},"provenance":"Job cutting setup"}}
        ]"#,
        ) else {
            unreachable!("job request")
        };
        let Some(Value::Object(pin)) = export.get_mut("factory_profile") else {
            unreachable!("profile pin")
        };
        pin.insert("notch_context".to_owned(), Value::Text(context.to_owned()));
        let mut running = Running::open(&session, &mut repository).expect("open");
        running.step(&draft).expect("drafts the two marks");
        running
            .step(&Value::Object(export))
            .expect("writes the used scope");
        running
            .step(&parse(r#"{"do":"save"}"#).expect("save step"))
            .expect("save both files");
        drop(running);
        let (mut store, _) = ProjectStore::open(repository).expect("reopen store");
        let project = store.load().expect("saved project").project;
        let file = |path| {
            std::str::from_utf8(
                project
                    .file(&FilePath::new(path).expect("path"))
                    .expect("artifact"),
            )
            .expect("text")
        };
        let strokes = notch_strokes_mm(file("exports/factory.dxf"));
        assert_eq!(strokes.len(), 4);
        let [mouth, tip] = strokes[2];
        assert!((tip[1] - mouth[1] - depth).abs() <= 0.001);
        let record = parse(file("exports/factory.dxf.record.json")).expect("companion");
        let record = record.as_object().expect("record");
        if context == "sample" {
            let composition = record["factory_composition"]
                .as_object()
                .expect("used sources");
            let sample = composition["sample_notch_geometry"]
                .as_object()
                .expect("sample decisions");
            let selected = sample["selected"].as_object().expect("selected source");
            assert_eq!(selected["source"].as_text(), Some("sample job"));
            let logical = record["factory_logical_notches"]
                .as_object()
                .expect("bound record");
            let entry = logical["entries"].as_list().expect("bindings")[0]
                .as_object()
                .expect("bound mark");
            let fields = entry["fields"].as_object().expect("used roles");
            let depth = fields["notch.sample.depth"]
                .as_object()
                .expect("depth role");
            let decision = depth["decision"]
                .as_object()
                .expect("effective declaration");
            assert_eq!(decision["provenance"].as_text(), Some("Job cutting setup"));
        } else {
            assert!(!record.contains_key("factory_composition"));
        }
    }
}

#[test]
fn named_dxf_production_policy_checks_only_the_inputs_it_uses() {
    let (session, draft, base) = bound_dxf_fixture();
    let profile = with_bound_sample(
        &base,
        r#"{"name":"sample_notch_geometry","type":"notch_spec","state":"unknown","resolve":"ask_human",
            "artifact_effect":"blocks_all","default":{"code":"V","depth_mm":9,"width_mm":9,"sample_mm":2}}"#,
    );
    let mut running = Running::open(&session, MemoryRepository::new()).expect("open drawing");
    running.step(&draft).expect("drafts the two marks");
    let drawing = running.pattern().expect("drawing");
    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    let check = |profile: &Profile, drawing: &Pattern| {
        DxfProfileInputs::bind(&request, profile)
            .expect("profile pin and format")
            .check_named_production_policy(drawing, FLATTENING)
    };
    let record = check(&profile, drawing)
        .expect("an open sample and an open HPGL pen map do not affect these DXF inputs");
    let record = record.as_object().expect("checked fields");
    assert_eq!(
        record["artifact_policy_stage"].as_text(),
        Some("production")
    );
    assert_eq!(record["approval"].as_text(), Some("unapproved"));
    let logical = record["factory_logical_notches"]
        .as_object()
        .expect("used bound roles");
    assert_eq!(logical["context"].as_text(), Some("production"));

    let mut missing_depth = drawing.clone();
    for mark in &mut missing_depth.pieces[0].marks {
        if let MarkKind::ProfileNotch(ref mut bindings) = mark.kind {
            bindings.production.depth = bindings.sample.depth;
        }
    }
    let mut unobserved = profile.clone();
    unobserved
        .parameters
        .iter_mut()
        .find(|field| field.name == "sample_notch_geometry")
        .expect("open declaration")
        .artifact_effect = None;
    let blocked = check(&unobserved, &missing_depth)
        .expect_err("the offered default is no substitute for production depth");
    assert_eq!(blocked.code, "release_unknown_blocking");
    assert_eq!(blocked.field, "notch.production.depth");

    let mut net = with_parameter(&profile, parse(r#"{"name":"seam_allowance_policy","type":"enum","state":"known","value":"excluded","domain":["included","excluded"]}"#).expect("known downstream allowance"));
    net.parameters
        .iter_mut()
        .find(|field| field.name == "cut_sew_swap")
        .expect("net boundary mapping")
        .value = Some(ParamValue::Bool(true));
    let net = check(&net, &missing_depth).expect("the net contour has no cut-notch dependency");
    assert!(!net
        .as_object()
        .expect("net decisions")
        .contains_key("factory_logical_notches"));

    for (field, parameter) in [
        (
            "seam_allowance_policy",
            r#"{"name":"seam_allowance_policy","type":"enum","state":"unknown","resolve":"ask_human","domain":["included","excluded"]}"#,
        ),
        (
            "shrinkage_xy_pct",
            r#"{"name":"shrinkage_xy_pct","type":"vec2f","state":"unknown","resolve":"ask_human","transformation_stage":"post_grade_pre_export"}"#,
        ),
    ] {
        let profile = with_parameter(&profile, parse(parameter).expect("open observation"));
        let refusal =
            check(&profile, drawing).expect_err("production policy blocks the used observation");
        assert_eq!(refusal.code, "release_unknown_blocking");
        assert!(refusal.field.contains(field), "{refusal}");
    }
}

#[test]
fn a_profile_replaces_authored_slit_depth_at_export() {
    let profile = resolved_notch_profile("slit", "6.25");
    let artifact = saved_profile_draft(&profile);
    let depths: Vec<_> = notch_strokes_mm(&artifact.text)
        .into_iter()
        .map(|[start, end]| (end[0] - start[0]).hypot(end[1] - start[1]))
        .collect();
    assert!(!depths.is_empty());
    assert!(
        depths.iter().all(|depth| (depth - 6.25).abs() <= 0.001),
        "{depths:?}"
    );
    let record = parse(&artifact.record).expect("draft record");
    let format = record.as_object().expect("record")["factory_format"]
        .as_object()
        .expect("format");
    let fields = format["fields"].as_object().expect("fields");
    let notch = fields["notch_geometry"]
        .as_object()
        .expect("applied geometry")["value"]
        .as_object()
        .expect("notch value");
    assert_eq!(notch["code"].as_text(), Some("slit"));
    assert_eq!(notch["depth_mm"].as_text(), Some("6.25"));
    assert_eq!(notch["sample_mm"].as_int(), Some(3));
}

fn resolved_notch_profile(code: &str, depth: &str) -> Profile {
    let mut profile = open_notch_profile("blocks_release");
    profile
        .parameters
        .retain(|field| field.name != "notch_geometry");
    with_parameter(
        &profile,
        parse(&format!(
            r#"{{
      "name":"notch_geometry", "type":"notch_spec", "state":"known",
      "value":{{"code":"{code}","depth_mm":"{depth}","sample_mm":3}}
    }}"#,
        ))
        .expect("slit geometry declaration"),
    )
}

#[test]
fn the_slit_writer_refuses_an_undefined_direction() {
    let profile = resolved_notch_profile("slit", "6.25");
    let mut drawing = skirt_drawing();
    let mark = drawing
        .pieces
        .iter_mut()
        .flat_map(|piece| &mut piece.marks)
        .find(|mark| mark.kind != MarkKind::Drill)
        .expect("cut notch");
    mark.toward = mark.at;
    let request = request(DxfTarget::AamaNamedR12, "factory-a", "2.0", "1.3.0");
    let refusal = DxfProfileInputs::bind(&request, &profile)
        .expect("format fields")
        .write_named_draft(&drawing, FLATTENING)
        .expect_err("zero direction refuses");
    assert_eq!(refusal.field, "parameters[notch_geometry]");
    assert!(refusal.message.contains("authored mark has no direction"));
}

#[test]
fn a_profile_refuses_unimplemented_notch_shapes_and_depths_that_round_to_zero() {
    for (shape, depth, code) in [
        ("T", "6.25", "dialect_notch_geometry_unavailable"),
        ("slit", "0.0004", "profile_notch_depth_invalid"),
    ] {
        let profile = resolved_notch_profile(shape, depth);
        let mut running = drafted_skirt(with_saved_profile(&profile));
        let refusal = running
            .step(&draft_export_step())
            .expect_err("notch draft refused")
            .to_value();
        let diagnostic = refusal.as_object().expect("diagnostic");
        assert_eq!(diagnostic["failed"].as_text(), Some(code));
        assert!(diagnostic["message"]
            .as_text()
            .expect("field")
            .contains("parameters[notch_geometry].value"));
        assert!(!running.has_file("exports/factory.dxf"));
        assert!(!running.has_file("exports/factory.dxf.record.json"));
    }
}

#[test]
fn a_named_v_notch_uses_explicit_width_and_depth() {
    let mut profile = open_notch_profile("blocks_release");
    profile
        .parameters
        .retain(|field| field.name != "notch_geometry");
    let profile = with_parameter(
        &profile,
        parse(
            r#"{
      "name":"notch_geometry", "type":"notch_spec", "state":"known",
      "value":{"code":"V","depth_mm":"6.25","sample_mm":3,"width_mm":4}
    }"#,
        )
        .expect("V shape declaration"),
    );
    let artifact = saved_profile_draft(&profile);
    let strokes = notch_strokes_mm(&artifact.text);
    let source = skirt_drawing();
    let count = source
        .pieces
        .iter()
        .flat_map(|piece| &piece.marks)
        .filter(|mark| mark.kind != MarkKind::Drill)
        .count();
    assert!(count > 0);
    assert_eq!(strokes.len(), 2 * count);
    let (pairs, remainder) = strokes.as_chunks::<2>();
    assert!(remainder.is_empty());
    for &[[left, tip], [right, same_tip]] in pairs {
        assert_eq!(tip, same_tip);
        let width = (right[0] - left[0]).hypot(right[1] - left[1]);
        let depth = (tip[0] - f64::midpoint(left[0], right[0]))
            .hypot(tip[1] - f64::midpoint(left[1], right[1]));
        assert!((width - 4.0).abs() <= 0.001, "{width}");
        assert!((depth - 6.25).abs() <= 0.001, "{depth}");
    }
    assert!(artifact.record.contains("\"width_mm\": 4"));
    assert!(artifact.record.contains("\"sample_mm\": 3"));
}

#[test]
fn a_v_notch_with_only_sample_data_needs_a_recorded_width() {
    let profile = resolved_notch_profile("V", "6.25");
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let refusal = running
        .step(&draft_export_step())
        .expect_err("explicit width required")
        .to_value();
    let diagnostic = refusal.as_object().expect("diagnostic");
    assert_eq!(
        diagnostic["failed"].as_text(),
        Some("profile_field_missing")
    );
    assert!(diagnostic["message"]
        .as_text()
        .expect("width path")
        .contains("parameters[notch_geometry].value.width_mm"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

fn open_shrinkage_profile(effect: &str) -> Profile {
    let mut profile = open_notch_profile("blocks_release");
    profile
        .parameters
        .retain(|field| field.name != "notch_geometry");
    with_parameter(
        &profile,
        parse(&format!(
            r#"{{
      "name":"shrinkage_xy_pct", "type":"vec2f", "state":"unknown",
      "default":[2,1], "resolve":"ask_human", "artifact_effect":"{effect}",
      "transformation_stage":"post_grade_pre_export"
    }}"#
        ))
        .expect("open shrinkage declaration"),
    )
}

#[test]
fn open_material_shrinkage_is_badged_without_using_the_offered_pair() {
    let profile = open_shrinkage_profile("blocks_release");
    let artifact = saved_profile_draft(&profile);
    let label = "Material shrinkage is open - drawing is uncompensated";
    assert!(artifact.text.contains(label));
    let mut without_shrinkage = profile.clone();
    without_shrinkage
        .parameters
        .retain(|field| field.name != "shrinkage_xy_pct");
    let original = saved_profile_draft(&without_shrinkage);
    assert_eq!(
        notch_strokes_mm(&original.text),
        notch_strokes_mm(&artifact.text)
    );
    assert!(original.text.contains("\n  0\nPOLYLINE\n  8\nCUT\n"));
    let cut = |text: &str| {
        text.split("\n  0\nPOLYLINE\n  8\nCUT\n")
            .skip(1)
            .map(|part| {
                part.split("\n  0\nSEQEND\n")
                    .next()
                    .expect("cut boundary")
                    .to_owned()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(cut(&original.text), cut(&artifact.text));
    let record = parse(&artifact.record).expect("record");
    let root = record.as_object().expect("record object");
    let open = root["factory_unresolved_fields"]
        .as_list()
        .expect("open fields");
    assert_eq!(open.len(), 1);
    let shrinkage = open[0].as_object().expect("material observation");
    assert_eq!(
        shrinkage["field"].as_text(),
        Some("parameters[shrinkage_xy_pct]")
    );
    assert_eq!(
        shrinkage["transformation_stage"].as_text(),
        Some("post_grade_pre_export")
    );
    assert_eq!(shrinkage["resolve"].as_text(), Some("ask_human"));
    assert_eq!(shrinkage["disposition"].as_text(), Some("badge"));
    assert_eq!(
        shrinkage["effect"].as_text(),
        Some("shrinkage_compensation_omitted")
    );
    assert!(!shrinkage.contains_key("value"));
}

#[test]
fn explicitly_blocking_shrinkage_refuses_both_draft_files() {
    let profile = open_shrinkage_profile("blocks_all");
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let refusal = running
        .step(&draft_export_step())
        .expect_err("unresolved blocking shrinkage")
        .to_value();
    let diagnostic = refusal.as_object().expect("diagnostic");
    assert_eq!(
        diagnostic["failed"].as_text(),
        Some("release_unknown_blocking")
    );
    assert!(diagnostic["message"]
        .as_text()
        .expect("shrinkage path")
        .contains("parameters[shrinkage_xy_pct].value"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

fn shrinkage_profile(original: &Profile, x: i64, y: i64) -> Profile {
    with_parameter(
        original,
        parse(&format!(
            r#"{{
      "name":"shrinkage_xy_pct", "type":"vec2f", "state":"known",
      "value":[{x},{y}], "transformation_stage":"post_grade_pre_export"
    }}"#
        ))
        .expect("measured shrinkage declaration"),
    )
}

fn boundary_points_mm(text: &str, layer: &str) -> Vec<[f64; 2]> {
    let vertex = format!("\n  0\nVERTEX\n  8\n{layer}\n");
    text.split(&vertex)
        .skip(1)
        .map(|body| {
            let codes: Vec<_> = body.lines().take(4).collect();
            [codes[1], codes[3]].map(|amount| amount.parse().expect("DXF coordinate"))
        })
        .collect()
}

#[test]
fn recorded_shrinkage_compensates_only_the_exported_geometry() {
    let base = resolved_notch_profile("slit", "6.25");
    let original = saved_profile_draft(&base);
    let compensated = saved_profile_draft(&shrinkage_profile(&base, 2, -1));
    for boundary in ["CUT", "DRAW"] {
        let before = boundary_points_mm(&original.text, boundary);
        let after = boundary_points_mm(&compensated.text, boundary);
        assert!(!before.is_empty());
        assert_eq!(after.len(), before.len());
        for ([x, y], [actual_x, actual_y]) in before.into_iter().zip(after) {
            assert!((actual_x - x * 100.0 / 98.0).abs() <= 0.000_501);
            assert!((actual_y - y * 100.0 / 101.0).abs() <= 0.000_501);
        }
    }
    for [anchor, tip] in notch_strokes_mm(&compensated.text) {
        let depth = (tip[0] - anchor[0]).hypot(tip[1] - anchor[1]);
        assert!((depth - 6.25).abs() <= 0.001);
    }
    assert!(compensated.text.contains("Material shrinkage compensated"));
    let record = parse(&compensated.record).expect("record");
    let format = record.as_object().expect("root")["factory_format"]
        .as_object()
        .expect("format");
    let fields = format["fields"].as_object().expect("selected fields");
    let shrinkage = fields["shrinkage_xy_pct"].as_object().expect("transform");
    assert_eq!(
        shrinkage["transformation_stage"].as_text(),
        Some("post_grade_pre_export")
    );
    assert_eq!(
        shrinkage["value"].as_list(),
        Some([Value::Int(2), Value::Int(-1)].as_slice())
    );
    assert_eq!(
        record.as_object().expect("root")["tessellation_achieved_um"].as_int(),
        Some(13)
    );
}

#[test]
fn compensated_cutting_width_is_checked_before_files_are_staged() {
    let source = skirt_drawing();
    let widest = source
        .pieces
        .iter()
        .map(|piece| piece.across_grain_width().expect("source width"))
        .max()
        .expect("pieces");
    let limit_mm = (widest + 999) / 1_000;
    let base = with_parameter(
        &resolved_notch_profile("slit", "6.25"),
        parse(&format!(
            r#"{{"name":"max_cutting_width_mm","type":"f32","state":"known","value":{limit_mm}}}"#
        ))
        .expect("width limit that admits the base piece"),
    );
    let _uncompensated = saved_profile_draft(&base);
    let profile = shrinkage_profile(&base, 10, 10);
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let refusal = running
        .step(&draft_export_step())
        .expect_err("compensation exceeds cutting width")
        .to_value();
    let diagnostic = refusal.as_object().expect("diagnostic");
    assert!(diagnostic["message"]
        .as_text()
        .expect("profile width diagnostic")
        .contains("max_cutting_width_mm"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

#[test]
fn shrinkage_refuses_a_lost_axis_and_excess_flattening() {
    let base = resolved_notch_profile("slit", "6.25");
    for (x, y, code, path) in [
        (0, 100, "profile_shrinkage_percent_invalid", ".value[1]"),
        (90, 0, "profile_shrinkage_geometry_invalid", ".value"),
    ] {
        let profile = shrinkage_profile(&base, x, y);
        let mut running = drafted_skirt(with_saved_profile(&profile));
        let refusal = running
            .step(&draft_export_step())
            .expect_err("invalid compensation")
            .to_value();
        let diagnostic = refusal.as_object().expect("diagnostic");
        assert_eq!(diagnostic["failed"].as_text(), Some(code));
        assert!(diagnostic["message"]
            .as_text()
            .expect("compensation path")
            .contains(&format!("parameters[shrinkage_xy_pct]{path}")));
        assert!(!running.has_file("exports/factory.dxf"));
        assert!(!running.has_file("exports/factory.dxf.record.json"));
    }
}

fn drafted_radius_panel(repository: MemoryRepository) -> Running<MemoryRepository> {
    let session = parse(
        r#"{
          "format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV","inputs":[],
          "recipe":"let r: length = 5 mm\nlet h: length = 10 mm\n"
        }"#,
    )
    .expect("session with a 5 mm circular arc");
    let draft = parse(
        r#"{
          "do":"draft","style":"test","size":"M","pieces":[{
            "name":"panel","quantity":1,"start":["zero","zero"],
            "edges":[
              {"through":["r","r"],"to":["zero","h"],"width":"zero","corner":"miter"},
              {"to":["-r","h"],"width":"zero","corner":"miter"},
              {"to":["-r","zero"],"width":"zero","corner":"miter"},
              {"to":["zero","zero"],"width":"zero","corner":"miter"}
            ],
            "grain":[[["-r","zero"],["-r","h"]]]
          }]
        }"#,
    )
    .expect("draft step");
    let mut running = Running::open(&session, repository).expect("open panel session");
    running.step(&draft).expect("draw the 5 mm panel");
    running
}

#[test]
fn shrinkage_checks_retained_bends_at_the_exported_scale() {
    let base = resolved_notch_profile("slit", "6.25");
    for (x, y, limit, refusal) in [
        (20, 20, "6", None),
        (-25, -25, "4.5", Some("compensated circular cut bend")),
        (20, 0, "3", None),
        (20, 0, "6", Some("cannot establish the compensated")),
    ] {
        let profile = with_parameter(
            &shrinkage_profile(&base, x, y),
            parse(&format!(
                r#"{{"name":"min_knife_radius_mm","type":"f32","state":"known","value":"{limit}"}}"#
            ))
            .expect("selected minimum"),
        );
        let mut running = drafted_radius_panel(with_saved_profile(&profile));
        let export = running.step(&draft_export_step());
        if let Some(message) = refusal {
            let failure = export
                .expect_err("the compensated radius cannot pass")
                .to_value();
            let diagnostic = failure.as_object().expect("diagnostic")["message"]
                .as_text()
                .expect("field and reason");
            assert!(diagnostic.contains("min_knife_radius_mm"), "{diagnostic}");
            assert!(diagnostic.contains(message), "{diagnostic}");
        } else {
            export.expect("compensated radius passes");
        }
        assert_eq!(running.has_file("exports/factory.dxf"), refusal.is_none());
        assert_eq!(
            running.has_file("exports/factory.dxf.record.json"),
            refusal.is_none()
        );
    }
}

fn draft_with_layers(layers: &str) -> Value {
    let Value::Object(mut step) = draft_export_step() else {
        unreachable!("export object")
    };
    let Some(Value::Object(request)) = step.get_mut("factory_profile") else {
        unreachable!("profile request")
    };
    request.insert("layers".to_owned(), parse(layers).expect("profile layers"));
    Value::Object(step)
}

fn draft_format_layers() -> Value {
    draft_with_layers(
        r#"[
              {"layer":"preference","source":"job format",
               "parameter":{"name":"units","type":"enum","state":"preference",
                            "domain":["mm","cm"],"value":"mm","provenance":"Job setting"}},
              {"layer":"hard_restriction","source":"design unit requirement",
               "parameter":{"name":"units","type":"enum","state":"choice","domain":["mm"]}}
        ]"#,
    )
}

#[test]
fn named_draft_composes_the_pinned_format_and_records_the_selected_source() {
    let mut profile = resolved_notch_profile("slit", "6.25");
    let units = &mut profile.parameters[0];
    units.state = State::Preference;
    units.value = Some(ParamValue::Symbol("cm".to_owned()));
    units.provenance = Some("Factory unit setting".to_owned());
    let artifact = saved_profile_export(&profile, &draft_format_layers());
    let record = parse(&artifact.record).expect("record");
    let root = record.as_object().expect("record object");
    let format = root["factory_format"].as_object().expect("format");
    let fields = format["fields"].as_object().expect("format fields");
    assert_eq!(
        fields["units"].as_object().expect("units")["value"].as_text(),
        Some("mm")
    );
    let composition = root["factory_composition"]
        .as_object()
        .expect("layer decisions");
    let decisions = composition["units"].as_object().expect("unit decisions");
    let selected = decisions["selected"].as_object().expect("selected source");
    assert_eq!(selected["layer"].as_text(), Some("preference"));
    assert_eq!(selected["source"].as_text(), Some("job format"));
    let excluded = decisions["excluded"].as_list().expect("excluded source");
    let excluded = excluded[0].as_object().expect("excluded factory");
    assert_eq!(excluded["source"].as_text(), Some("factory-a@1.3.0"));
    let restrictions = decisions["restrictions"]
        .as_list()
        .expect("hard restrictions");
    let hard = restrictions[0]
        .as_object()
        .expect("hard design requirement");
    assert_eq!(hard["source"].as_text(), Some("design unit requirement"));
    assert!(artifact
        .text
        .contains("Factory profile includes preferences"));
}

#[test]
fn format_layers_preserve_unknowns_and_refuse_fixed_conflicts() {
    let mut fixed = resolved_notch_profile("slit", "6.25");
    fixed.parameters[0].value = Some(ParamValue::Symbol("cm".to_owned()));
    for (profile, code) in [
        (named_profile(), "release_unknown_blocking"),
        (fixed, "profile_layer_conflict"),
    ] {
        let mut running = drafted_skirt(with_saved_profile(&profile));
        let failure = running
            .step(&draft_format_layers())
            .expect_err("unavailable units")
            .to_value();
        let diagnostic = failure.as_object().expect("diagnostic");
        assert_eq!(diagnostic["failed"].as_text(), Some(code));
        let message = diagnostic["message"].as_text().expect("diagnostic text");
        assert!(message.contains("parameters[units]"));
        if code == "profile_layer_conflict" {
            assert!(message.contains("factory-a@1.3.0"));
            assert!(message.contains("design unit requirement"));
        }
        assert!(!running.has_file("exports/factory.dxf"));
        assert!(!running.has_file("exports/factory.dxf.record.json"));
    }
}

#[test]
fn named_draft_retries_never_escape_a_composed_boolean_domain() {
    let mut profile = resolved_notch_profile("slit", "6.25");
    profile.parameters[2].state = State::Choice;
    profile.parameters[2].value = None;
    let profile = with_parameter(
        &profile,
        parse(
            r#"{"name":"seam_allowance_policy","type":"enum","state":"known",
                "domain":["included","excluded"],"value":"excluded"}"#,
        )
        .expect("downstream allowance"),
    );
    let open_choice = saved_profile_draft(&profile);
    assert!(open_choice.record.contains("sew_as_1"));

    let request = draft_with_layers(
        r#"[
          {"layer":"hard_restriction","source":"design cut boundary",
           "parameter":{"name":"cut_sew_swap","type":"bool","state":"known","value":false}}
        ]"#,
    );
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let failure = running
        .step(&request)
        .expect_err("downstream mapping is forbidden")
        .to_value();
    let diagnostic = failure.as_object().expect("diagnostic");
    assert_eq!(diagnostic["failed"].as_text(), Some("dialect_unregistered"));
    assert!(diagnostic["message"]
        .as_text()
        .expect("mapping conflict")
        .contains("parameters[seam_allowance_policy]"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

#[test]
fn composed_enum_limits_keep_the_original_rule_executable() {
    let metric_rule = r#"{"op":"is","parameter":"units","value":"cm"}"#;
    for (condition, feasible) in [
        (format!(r#"{{"op":"not","condition":{metric_rule}}}"#), true),
        (metric_rule.to_owned(), false),
    ] {
        let profile = resolved_notch_profile("slit", "6.25");
        let Value::Object(mut file) = profile.to_value() else {
            unreachable!("profile object");
        };
        let rules = parse(&format!(
            r#"[{{"ast_version":1,"id":"receiver-unit-rule",
              "scope":{{"artifact":"dxf-aama-named"}},"status":"hard","provenance":[],
              "template":[{{"text":"The receiver unit rule must hold."}}],"condition":{condition}
            }}]"#
        ))
        .expect("rule");
        file.insert("constraints_ast".to_owned(), rules);
        let profile = Profile::from_value(&Value::Object(file))
            .expect("rule uses a symbol in the saved domain");
        let mut running = drafted_skirt(with_saved_profile(&profile));
        let output = running.step(&draft_format_layers());
        if feasible {
            output.expect("the excluded symbol makes the negated condition true");
        } else {
            let failure = output
                .expect_err("the rule and restricted domain conflict")
                .to_value();
            let diagnostic = failure.as_object().expect("diagnostic");
            let message = diagnostic["message"].as_text().expect("rule verdict");
            assert!(
                message.contains("receiver unit rule must hold"),
                "{message}"
            );
        }
        assert_eq!(running.has_file("exports/factory.dxf"), feasible);
        assert_eq!(
            running.has_file("exports/factory.dxf.record.json"),
            feasible
        );
    }
}

#[test]
fn named_draft_composes_cutting_width_before_candidate_checks() {
    let profile = with_parameter(
        &resolved_notch_profile("slit", "6.25"),
        parse(r#"{"name":"max_cutting_width_mm","type":"f32","state":"choice","domain":[1,1520]}"#)
            .expect("factory widths"),
    );
    let restrictions = |width| {
        draft_with_layers(&format!(
            r#"[
              {{"layer":"hard_restriction","source":"job cutting table",
                "parameter":{{"name":"max_cutting_width_mm","type":"f32","state":"known","value":{width}}}}}
            ]"#,
        ))
    };
    let written = saved_profile_export(&profile, &restrictions(1520));
    let record = parse(&written.record).expect("record");
    let root = record.as_object().expect("record object");
    let width = root["factory_candidate_fields"]
        .as_object()
        .expect("candidate fields")["max_cutting_width_mm"]
        .as_object()
        .expect("selected width");
    assert_eq!(width["value"].as_text(), Some("1520"));
    let choices = root["factory_composition"]
        .as_object()
        .expect("profile layers")["max_cutting_width_mm"]
        .as_object()
        .expect("composed width");
    assert_eq!(
        choices["allowed"].as_list(),
        Some([Value::Int(1520)].as_slice())
    );

    let mut running = drafted_skirt(with_saved_profile(&profile));
    let failure = running
        .step(&restrictions(1))
        .expect_err("no other width is allowed")
        .to_value();
    let message = failure.as_object().expect("diagnostic")["message"]
        .as_text()
        .expect("width");
    assert!(
        message.contains("parameters[max_cutting_width_mm]"),
        "{message}"
    );
    assert!(
        message.contains("maximum cutting width is 1 mm"),
        "{message}"
    );
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}

#[test]
fn named_draft_composes_only_fields_read_by_its_applicable_conditions() {
    let mut base = with_parameter(
        &resolved_notch_profile("slit", "6.25"),
        parse(
            r#"{"name":"spline_policy","type":"enum","state":"known",
                "domain":["explode_bulge","flatten_chord_0.1mm"],"value":"flatten_chord_0.1mm"}"#,
        )
        .expect("factory spline policy"),
    );
    base.accepts.push("pdf-a0".to_owned());
    let request = draft_with_layers(
        r#"[
          {"layer":"hard_restriction","source":"job geometry",
           "parameter":{"name":"spline_policy","type":"enum","state":"choice","domain":["explode_bulge"]}}
        ]"#,
    );
    for (target, used) in [("pdf-a0", false), ("dxf-aama-named", true)] {
        let Value::Object(mut file) = base.to_value() else {
            unreachable!("profile object");
        };
        let rules = parse(&format!(
            r#"[{{"ast_version":1,"id":"target-spline-rule",
              "scope":{{"artifact":"{target}"}},"status":"hard","provenance":[],
              "template":[{{"text":"Use the receiver's spline policy."}}],
              "condition":{{"op":"is","parameter":"spline_policy","value":"flatten_chord_0.1mm"}}
            }}]"#,
        ))
        .expect("target rule");
        file.insert("constraints_ast".to_owned(), rules);
        let profile = Profile::from_value(&Value::Object(file)).expect("profile with rule");
        if used {
            let mut running = drafted_skirt(with_saved_profile(&profile));
            let failure = running
                .step(&request)
                .expect_err("rule reads the conflicting field")
                .to_value();
            let diagnostic = failure.as_object().expect("diagnostic");
            assert_eq!(
                diagnostic["failed"].as_text(),
                Some("profile_layer_conflict")
            );
            let message = diagnostic["message"].as_text().expect("source conflict");
            assert!(message.contains("parameters[spline_policy]"));
            assert!(message.contains("job geometry"));
            assert!(message.contains("factory-a@1.3.0"));
            assert!(!running.has_file("exports/factory.dxf"));
            assert!(!running.has_file("exports/factory.dxf.record.json"));
        } else {
            let artifact = saved_profile_export(&profile, &request);
            assert!(!artifact.record.contains("factory_composition"));
            assert!(!artifact.record.contains("spline_policy"));
        }
    }
}

#[test]
fn named_draft_compensates_with_the_composed_material_pair() {
    let base = resolved_notch_profile("slit", "6.25");
    let original = saved_profile_draft(&base);
    let mut profile = shrinkage_profile(&base, 2, -1);
    let shrinkage = profile
        .parameters
        .iter_mut()
        .find(|field| field.name == "shrinkage_xy_pct")
        .expect("factory shrinkage");
    shrinkage.state = State::Preference;
    shrinkage.provenance = Some("Factory material setting".to_owned());
    let request = draft_with_layers(
        r#"[
          {"layer":"hard_restriction","source":"material treatment",
           "parameter":{"name":"shrinkage_xy_pct","type":"vec2f","state":"known","value":[1,0],
                        "transformation_stage":"post_grade_pre_export"}},
          {"layer":"preference","source":"job material",
           "parameter":{"name":"shrinkage_xy_pct","type":"vec2f","state":"preference","value":[1,0],
                        "provenance":"Job material setting","transformation_stage":"post_grade_pre_export"}}
        ]"#,
    );
    let draft = saved_profile_export(&profile, &request);
    let points = boundary_points_mm(&original.text, "CUT");
    let scaled = boundary_points_mm(&draft.text, "CUT");
    assert!(!points.is_empty());
    assert_eq!(points.len(), scaled.len());
    for ([x, y], [scaled_x, scaled_y]) in points.into_iter().zip(scaled) {
        assert!((scaled_x - x * 100.0 / 99.0).abs() <= 0.000_501);
        assert!((scaled_y - y).abs() <= f64::EPSILON);
    }

    let record = parse(&draft.record).expect("record");
    let root = record.as_object().expect("record object");
    let decisions = root["factory_composition"]
        .as_object()
        .expect("composition");
    let material = decisions["shrinkage_xy_pct"]
        .as_object()
        .expect("material sources");
    let selected = material["selected"].as_object().expect("selected source");
    assert_eq!(selected["source"].as_text(), Some("job material"));
    let pair = Value::List(vec![Value::Int(1), Value::Int(0)]);
    assert_eq!(selected["value"], pair);
    assert_eq!(material["allowed"].as_list(), Some([pair].as_slice()));
    assert!(draft.text.contains("Material shrinkage compensated"));
}

#[test]
fn material_layers_leave_an_open_factory_observation_open() {
    let profile = open_shrinkage_profile("blocks_release");
    let request = draft_with_layers(
        r#"[
          {"layer":"hard_restriction","source":"material treatment",
           "parameter":{"name":"shrinkage_xy_pct","type":"vec2f","state":"known","value":[1,0],
                        "transformation_stage":"post_grade_pre_export"}}
        ]"#,
    );
    let draft = saved_profile_export(&profile, &request);
    assert!(draft
        .text
        .contains("Material shrinkage is open - drawing is uncompensated"));
    let record = parse(&draft.record).expect("record");
    let root = record.as_object().expect("record object");
    let decisions = root["factory_composition"]
        .as_object()
        .expect("composition");
    let material = decisions["shrinkage_xy_pct"]
        .as_object()
        .expect("material sources");
    let selected = material["selected"].as_object().expect("selected source");
    assert_eq!(selected["state"].as_text(), Some("unknown"));
    assert!(!selected.contains_key("value"));
}

fn draft_notch_layers() -> Value {
    draft_with_layers(
        r#"[
          {"layer":"hard_restriction","source":"design units",
           "parameter":{"name":"units","type":"enum","state":"choice","domain":["mm"]}},
          {"layer":"hard_restriction","source":"cutting tool",
           "parameter":{"name":"notch_geometry","type":"notch_spec","state":"known",
                        "value":{"code":"V","depth_mm":"6.25","sample_mm":3,"width_mm":4}}},
          {"layer":"preference","source":"job notch",
           "parameter":{"name":"notch_geometry","type":"notch_spec","state":"preference",
                        "value":{"code":"V","depth_mm":"6.25","sample_mm":3,"width_mm":4},
                        "provenance":"Job cutting setup"}}
        ]"#,
    )
}

#[test]
fn named_draft_composes_notch_shape_when_it_emits_the_marks() {
    let mut profile = resolved_notch_profile("slit", "6.25");
    let notch = profile
        .parameters
        .iter_mut()
        .find(|field| field.name == "notch_geometry")
        .expect("factory notch");
    notch.state = State::Preference;
    notch.provenance = Some("Factory tool preference".to_owned());
    let artifact = saved_profile_export(&profile, &draft_notch_layers());
    let lines = notch_strokes_mm(&artifact.text);
    let (pairs, remainder) = lines.as_chunks::<2>();
    assert!(!pairs.is_empty());
    assert!(remainder.is_empty());
    for &[[left, tip], [right, same_tip]] in pairs {
        assert_eq!(tip, same_tip);
        assert!(((right[0] - left[0]).hypot(right[1] - left[1]) - 4.0).abs() <= 0.001);
    }

    let record = parse(&artifact.record).expect("record");
    let decisions = record.as_object().expect("record object")["factory_composition"]
        .as_object()
        .expect("composition");
    assert!(decisions.contains_key("units"));
    let notch = decisions["notch_geometry"]
        .as_object()
        .expect("notch sources");
    let selected = notch["selected"].as_object().expect("selected source");
    assert_eq!(selected["source"].as_text(), Some("job notch"));
    let shape = selected["value"].as_object().expect("notch geometry");
    assert_eq!(shape["width_mm"].as_int(), Some(4));
}

#[test]
fn a_notch_layer_conflict_only_applies_to_candidates_that_emit_the_marks() {
    let mut base = resolved_notch_profile("slit", "6.25");
    base.parameters[2].value = Some(ParamValue::Bool(true));
    let mut profile = with_parameter(
        &base,
        parse(
            r#"{"name":"seam_allowance_policy","type":"enum","state":"preference",
                "domain":["included","excluded"],"value":"included","provenance":"Factory mapping"}"#,
        )
        .expect("revisable allowance"),
    );
    let request = draft_notch_layers();
    let artifact = saved_profile_export(&profile, &request);
    assert!(artifact
        .text
        .contains("Seam allowance generated downstream"));
    assert!(notch_strokes_mm(&artifact.text).is_empty());
    let record = parse(&artifact.record).expect("record");
    let layer_record = record.as_object().expect("record object")["factory_composition"]
        .as_object()
        .expect("other layers");
    assert!(layer_record.contains_key("units"));
    assert!(!layer_record.contains_key("notch_geometry"));

    let allowance = profile
        .parameters
        .iter_mut()
        .find(|field| field.name == "seam_allowance_policy")
        .expect("fixed allowance");
    allowance.state = State::Known;
    allowance.provenance = None;
    let mut running = drafted_skirt(with_saved_profile(&profile));
    let failure = running
        .step(&request)
        .expect_err("the notch is now required")
        .to_value();
    let diagnostic = failure.as_object().expect("diagnostic");
    assert_eq!(
        diagnostic["failed"].as_text(),
        Some("profile_layer_conflict")
    );
    let message = diagnostic["message"].as_text().expect("source conflict");
    assert!(message.contains("parameters[notch_geometry]"));
    assert!(message.contains("factory-a@1.3.0"));
    assert!(message.contains("cutting tool"));
    assert!(!running.has_file("exports/factory.dxf"));
    assert!(!running.has_file("exports/factory.dxf.record.json"));
}
