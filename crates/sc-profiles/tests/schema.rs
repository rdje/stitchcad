//! The Factory Profile file: the roadmap's own example, and what a mistake in one is told.
#![allow(clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
use sc_artifacts::{DrawnPiece, Line, NotchGeometry, Pattern};
use sc_constraints::{
    CoreItem, Expr, Limits, Outcome, Rational, Scope, Status, TemplatePart, Value as Operand,
};
use sc_core::command::{ArtifactDisposition, ArtifactStage};
use sc_core::ontology::{
    EntityId, NotchDimensionBindings, NotchProfileBindings, ProfileParameterRef,
};
use sc_geometry::{Allowance, Corner, Curve, Outline, Point};
use sc_profiles::{
    check_curve_continuity, check_cut_intersections, check_cutting_width, check_knife_radius,
    check_offset_knife_radius, check_succession, decimal_text, parse_decimal, CandidateOutcome,
    CandidateStop, ContentVersion, GeometryRejection, NotchContext, ParamValue, Profile,
    ProfileSolveError, Refusal, State,
};
use sc_store::{parse, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture() -> Value {
    Profile::from_value(&roadmap_example())
        .expect("the roadmap example validates")
        .to_value()
}

#[test]
fn logical_bindings_resolve_within_one_profile_edition() {
    let name = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
    let reference = ProfileParameterRef::new(name.parse::<EntityId>().expect("logical identity"));
    let mut file = fixture();
    let original = Profile::from_value(&file).expect("legacy profile");
    let previous_bytes = file.to_text();
    assert_eq!(original.to_value().to_text(), previous_bytes);
    assert!(original.bound_parameter(reference).is_none());
    top(&mut file).insert(
        "logical_bindings".to_owned(),
        Value::Object(BTreeMap::from([(name.to_owned(), text("units"))])),
    );
    let bound = Profile::read(&file, &evidence()).expect("binding names an actual declaration");
    assert_eq!(bound.to_value(), file);
    let units = bound.bound_parameter(reference).expect("bound field");
    assert_eq!(units.name, "units");
    assert_eq!(units.state, State::Unknown);
    assert!(
        units.value.is_none(),
        "binding never substitutes offered units"
    );
    assert_ne!(bound.content_digest(), original.content_digest());
    assert_eq!(
        check_succession(&original, &bound)
            .expect_err("identity map changed")
            .code,
        "profile_change_without_version"
    );
    let mut newer = bound.clone();
    newer.content_version = ContentVersion(1, 4, 0);
    check_succession(&original, &newer).expect("a new edition can add the binding");
    assert!(original.bound_parameter(reference).is_none());
}

#[test]
fn malformed_missing_and_repeated_logical_bindings_are_refused() {
    let id = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
    for (bindings, expected) in [
        (
            BTreeMap::from([("private-invalid-id".to_owned(), text("units"))]),
            "profile_field_malformed",
        ),
        (
            BTreeMap::from([(id.to_owned(), text("min_knife_radius_mm"))]),
            "profile_binding_declaration_missing",
        ),
        (
            BTreeMap::from([
                (id.to_owned(), text("units")),
                (id.to_ascii_lowercase(), text("units")),
            ]),
            "profile_binding_repeated",
        ),
    ] {
        let mut file = fixture();
        top(&mut file).insert("logical_bindings".to_owned(), Value::Object(bindings));
        let refusals = Profile::from_value(&file).expect_err("invalid logical binding");
        assert_eq!(refusals.len(), 1);
        assert_eq!(refusals[0].code, expected);
        assert!(refusals[0].field.starts_with("logical_bindings["));
        assert!(!refusals[0].to_string().contains("private-invalid-id"));
    }
}

fn notch_binding_fixture() -> (Value, NotchProfileBindings) {
    let id = |number| ProfileParameterRef::new(EntityId::from_bits(number));
    let mut file = fixture();
    let Some(Value::List(parameters)) = top(&mut file).get_mut("parameters") else {
        panic!("profile parameters");
    };
    parameters.push(
        parse(
            r#"{"name":"sample_notch_geometry","type":"notch_spec","state":"assumed",
        "value":{"code":"V","depth_mm":2,"width_mm":3,"sample_mm":7}}"#,
        )
        .expect("sample geometry"),
    );
    parameters.push(
        parse(
            r#"{"name":"notch_encoding","type":"enum","state":"known",
        "domain":["drawn_geometry","coded_point"],"value":"drawn_geometry"}"#,
        )
        .expect("encoding"),
    );
    top(&mut file).insert(
        "logical_bindings".to_owned(),
        Value::Object(
            [
                (id(1), "notch_geometry"),
                (id(2), "sample_notch_geometry"),
                (id(3), "notch_encoding"),
                (id(4), "units"),
            ]
            .into_iter()
            .map(|(key, name)| (key.id().to_string(), text(name)))
            .collect(),
        ),
    );
    let bindings = NotchProfileBindings {
        style: id(1),
        sample: NotchDimensionBindings {
            depth: id(2),
            width: id(2),
        },
        production: NotchDimensionBindings {
            depth: id(1),
            width: id(1),
        },
        encoding: id(3),
    };
    (file, bindings)
}

#[test]
fn logical_notch_roles_use_only_the_named_dimension_context() {
    let (file, mut bindings) = notch_binding_fixture();
    let profile = Profile::read(&file, &evidence()).expect("validated factory edition");
    let sample = profile
        .notch_binding_fields(bindings, NotchContext::Sample)
        .expect("sample roles");
    assert_eq!(sample.style.name, "notch_geometry");
    assert_eq!(
        sample.encoding.value,
        Some(ParamValue::Symbol("drawn_geometry".to_owned()))
    );
    assert_eq!(sample.depth.state, State::Assumed);
    let Some(ParamValue::Notch(sample_dimensions)) = &sample.depth.value else {
        panic!("sample notch geometry");
    };
    assert_eq!(sample_dimensions.depth_mm, Rational::int(2));
    assert_eq!(sample_dimensions.width_mm, Some(Rational::int(3)));
    assert_eq!(sample.width, sample.depth);
    let production = profile
        .notch_binding_fields(bindings, NotchContext::Production)
        .expect("production roles");
    assert_eq!(production.depth.name, "notch_geometry");
    assert_eq!(production.depth.state, State::Known);
    assert_eq!(production.depth.evidence, ["ev:2026-07-14"]);

    let unrelated = ProfileParameterRef::new(EntityId::from_bits(4));
    bindings.sample.width = unrelated;
    let wrong = profile
        .notch_binding_fields(bindings, NotchContext::Sample)
        .expect_err("units are not notch geometry");
    assert_eq!(
        (wrong.code, wrong.field.as_str()),
        ("profile_binding_role_mismatch", "notch.sample.width")
    );
    assert!(profile
        .notch_binding_fields(bindings, NotchContext::Production)
        .is_ok());
    bindings.encoding = unrelated;
    let wrong = profile
        .notch_binding_fields(bindings, NotchContext::Production)
        .expect_err("a different enum cannot supply the encoding");
    assert_eq!(
        (wrong.code, wrong.field.as_str()),
        ("profile_binding_role_mismatch", "notch.encoding")
    );
    bindings.encoding = ProfileParameterRef::new(EntityId::from_bits(50));
    let missing = profile
        .notch_binding_fields(bindings, NotchContext::Production)
        .expect_err("a logical identity must be bound");
    assert_eq!(
        (missing.code, missing.field.as_str()),
        ("profile_binding_declaration_missing", "notch.encoding")
    );
}

#[test]
fn logical_notch_policy_follows_scope_stage_and_physical_style() {
    let (mut file, mut bindings) = notch_binding_fixture();
    let profile = Profile::read(&file, &evidence()).expect("legacy profile lacks a V width");
    let absent = profile
        .notch_artifact_scope(bindings, NotchContext::Production, ArtifactStage::Preview)
        .expect_err("a concrete V needs its physical width");
    assert_eq!(
        (absent.code, absent.field.as_str()),
        ("profile_field_missing", "notch.production.width")
    );
    let Some(Value::Object(production)) = parameter(&mut file, "notch_geometry").get_mut("value")
    else {
        panic!("production dimensions");
    };
    production.insert("width_mm".to_owned(), Value::Int(4));
    let sample = parameter(&mut file, "sample_notch_geometry");
    let offered = sample.remove("value").expect("offered dimensions");
    sample.insert("default".to_owned(), offered);
    sample.insert("state".to_owned(), text("unknown"));
    sample.insert("resolve".to_owned(), text("ask_human"));
    let profile = Profile::read(&file, &evidence()).expect("one open set of dimensions");
    for (stage, disposition) in [
        (ArtifactStage::Preview, ArtifactDisposition::Badge),
        (ArtifactStage::Draft, ArtifactDisposition::Sidecar),
        (ArtifactStage::Production, ArtifactDisposition::Block),
    ] {
        let scope = profile
            .notch_artifact_scope(bindings, NotchContext::Sample, stage)
            .expect("scoped policy decision");
        assert_eq!(scope.policy.disposition(), disposition);
        assert_eq!(scope.fields.len(), 4);
        let width = scope
            .fields
            .iter()
            .find(|field| field.role == "notch.sample.width")
            .expect("V uses width");
        assert_eq!(width.policy.disposition(), disposition);
        assert!(width.parameter.value.is_none());
    }
    let production = profile
        .notch_artifact_scope(bindings, NotchContext::Production, ArtifactStage::Preview)
        .expect("can preview the production dimensions");
    assert_eq!(production.policy.disposition(), ArtifactDisposition::Permit);

    let sample = parameter(&mut file, "sample_notch_geometry");
    sample.insert("artifact_effect".to_owned(), text("blocks_all"));
    let profile = Profile::read(&file, &evidence()).expect("mandatory sample observation");
    let mandatory = profile
        .notch_artifact_scope(bindings, NotchContext::Sample, ArtifactStage::Preview)
        .expect("scope for the required observation");
    assert_eq!(mandatory.policy.disposition(), ArtifactDisposition::Block);

    let Some(Value::Object(production)) = parameter(&mut file, "notch_geometry").get_mut("value")
    else {
        panic!("production dimensions");
    };
    production.insert("code".to_owned(), text("slit"));
    bindings.sample.depth = bindings.production.depth;
    let undeclared = ProfileParameterRef::new(EntityId::from_bits(50));
    bindings.sample.width = undeclared;
    let profile = Profile::read(&file, &evidence()).expect("same declarations with a slit");
    let slit = profile
        .notch_artifact_scope(bindings, NotchContext::Sample, ArtifactStage::Preview)
        .expect("slit geometry decisions");
    assert_eq!(slit.policy.disposition(), ArtifactDisposition::Permit);
    assert_eq!(
        slit.fields
            .iter()
            .map(|field| field.role)
            .collect::<Vec<_>>(),
        ["notch.style", "notch.sample.depth", "notch.encoding"],
    );
    let style = parameter(&mut file, "notch_geometry");
    let offered = style.remove("value").expect("offered style");
    style.remove("evidence");
    style.insert("default".to_owned(), offered);
    style.insert("state".to_owned(), text("unknown"));
    style.insert("resolve".to_owned(), text("ask_human"));
    bindings.sample.depth = undeclared;
    bindings.encoding = undeclared;
    let profile = Profile::read(&file, &evidence()).expect("open style");
    let open = profile
        .notch_artifact_scope(bindings, NotchContext::Sample, ArtifactStage::Preview)
        .expect("only the unobserved style affects the preview");
    assert_eq!(open.policy.disposition(), ArtifactDisposition::Badge);
    assert_eq!(open.fields.len(), 1);
    assert_eq!(open.fields[0].role, "notch.style");
    assert!(open.fields[0].parameter.value.is_none());
}

#[test]
fn logical_notch_settings_retain_physical_dimensions_and_policy() {
    let (mut file, bindings) = notch_binding_fixture();
    let Some(Value::Object(production)) = parameter(&mut file, "notch_geometry").get_mut("value")
    else {
        panic!("production dimensions");
    };
    production.insert("width_mm".to_owned(), Value::Int(4));
    let profile = Profile::read(&file, &evidence()).expect("both dimensions are recorded");
    let sample = profile
        .notch_artifact_scope(bindings, NotchContext::Sample, ArtifactStage::Preview)
        .expect("sample decisions");
    assert_eq!(sample.policy.disposition(), ArtifactDisposition::Badge);
    assert_eq!(
        sample.drawn_notch_geometry().expect("assumed dimensions"),
        NotchGeometry::V {
            depth_um: 2_000,
            width_um: 3_000
        }
    );
    let production = profile
        .notch_artifact_scope(bindings, NotchContext::Production, ArtifactStage::Draft)
        .expect("production dimensions for a draft");
    assert_eq!(
        production
            .drawn_notch_geometry()
            .expect("resolved dimensions"),
        NotchGeometry::V {
            depth_um: 5_000,
            width_um: 4_000
        }
    );

    let sample = parameter(&mut file, "sample_notch_geometry");
    let offered = sample.remove("value").expect("offered dimensions");
    sample.insert("default".to_owned(), offered);
    sample.insert("state".to_owned(), text("unknown"));
    sample.insert("resolve".to_owned(), text("ask_human"));
    let profile = Profile::read(&file, &evidence()).expect("sample dimensions remain open");
    let optional = profile
        .notch_artifact_scope(bindings, NotchContext::Sample, ArtifactStage::Draft)
        .expect("open dimensions qualify the draft");
    assert_eq!(optional.policy.disposition(), ArtifactDisposition::Sidecar);
    assert_eq!(
        optional.drawn_notch_geometry().expect("omits strokes"),
        NotchGeometry::Open
    );
    let mandatory = profile
        .notch_artifact_scope(bindings, NotchContext::Sample, ArtifactStage::Production)
        .expect("recorded refusal policy")
        .drawn_notch_geometry()
        .expect_err("production is blocked");
    assert_eq!(
        (mandatory.code, mandatory.field.as_str()),
        ("release_unknown_blocking", "notch.sample.depth")
    );

    parameter(&mut file, "notch_encoding").insert("value".to_owned(), text("coded_point"));
    let profile = Profile::read(&file, &evidence()).expect("the encoding itself is registered");
    let unsupported = profile
        .notch_artifact_scope(bindings, NotchContext::Production, ArtifactStage::Preview)
        .expect("encoding in scope")
        .drawn_notch_geometry()
        .expect_err("coded points need another writer");
    assert_eq!(
        (unsupported.code, unsupported.field.as_str()),
        ("dialect_notch_encoding_unavailable", "notch.encoding")
    );
}

fn evidence() -> BTreeSet<String> {
    ["ev:2026-07-14:acceptance#acme", "ev:2026-07-14"]
        .map(str::to_owned)
        .into()
}

/// The example block of roadmap §8 with its comments gone and each fractional literal as exact text.
fn roadmap_example() -> Value {
    let roadmap = fs::read_to_string(root().join("ROADMAP.md")).expect("the roadmap is there");
    let section = &roadmap[roadmap.find("## 8. Factory Profiles").expect("section 8")..];
    let block = &section[section.find("```jsonc\n").expect("its example") + 9..];
    let block = &block[..block.find("```").expect("its end")];
    let (mut out, mut rest, mut in_text) = (String::new(), block, false);
    while let Some(next) = rest.chars().next() {
        if in_text {
            in_text = next != '"';
        } else if rest.starts_with("//") {
            rest = &rest[rest.find('\n').expect("a line end")..];
            continue;
        } else if rest.starts_with("/*") {
            rest = &rest[rest.find("*/").expect("a comment's end") + 2..];
            continue;
        } else if next.is_ascii_digit() {
            let end = rest
                .find(|c: char| !c.is_ascii_digit() && c != '.')
                .expect("a number's end");
            let number = &rest[..end];
            if number.contains('.') {
                out.push_str(&format!("\"{number}\""));
            } else {
                out.push_str(number);
            }
            rest = &rest[end..];
            continue;
        } else {
            in_text = next == '"';
        }
        out.push(next);
        rest = &rest[next.len_utf8()..];
    }
    parse(&out).expect("the example is a value")
}

#[test]
fn the_roadmaps_example_keeps_its_frozen_bytes() {
    let profile = Profile::read(&roadmap_example(), &evidence()).expect("it validates");
    assert_eq!(
        sc_store::sha256_hex(profile.to_value().to_text().as_bytes()),
        "335529dbef5ed84cddefe8d4190af73126fe3e3494b129e296b7696b166ddb0b"
    );
    assert_eq!(profile.profile_id, "acme-cmt-pt");
    assert_eq!(profile.content_version, ContentVersion(1, 3, 0));
    assert_eq!(profile.parameters.len(), 10);
}

#[test]
fn a_profile_written_and_read_again_is_the_same_bytes() {
    let file = fixture();
    let profile = Profile::read(&file, &evidence()).expect("it validates");
    let again = Profile::read(&profile.to_value(), &evidence()).expect("it validates again");
    assert_eq!(profile, again);
    assert_eq!(again.to_value().to_text(), file.to_text());
}

#[test]
fn a_notch_width_is_explicit_exact_and_positive() {
    let mut file = fixture();
    let geometry = parameter(&mut file, "notch_geometry");
    geometry.insert(
        "value".to_owned(),
        parse(r#"{"code":"V","depth_mm":5,"sample_mm":3,"width_mm":"4.250"}"#)
            .expect("notch geometry"),
    );
    let profile = Profile::read(&file, &evidence()).expect("typed notch width");
    let notch = profile
        .parameters
        .iter()
        .find(|field| field.name == "notch_geometry")
        .expect("notch field");
    let Some(ParamValue::Notch(notch)) = &notch.value else {
        panic!("a notch value is required")
    };
    assert_eq!(notch.width_mm, Rational::new(17, 4));
    assert_eq!(notch.sample_mm, Rational::int(3));
    let canonical = profile.to_value();
    assert_eq!(
        Profile::read(&canonical, &evidence()).expect("round trip"),
        profile
    );

    for invalid in [0, -1] {
        let geometry = parameter(&mut file, "notch_geometry");
        let Some(Value::Object(notch)) = geometry.get_mut("value") else {
            panic!("notch object")
        };
        notch.insert("width_mm".to_owned(), Value::Int(invalid));
        let errors = Profile::from_value(&file).expect_err("non-positive width");
        assert!(errors
            .iter()
            .any(|error| error.field == "parameters[notch_geometry].value.width_mm"));
    }
}

fn parameter<'v>(file: &'v mut Value, name: &str) -> &'v mut BTreeMap<String, Value> {
    let Value::Object(top) = file else {
        panic!("a file is an object")
    };
    let Some(Value::List(items)) = top.get_mut("parameters") else {
        panic!("a file has parameters")
    };
    items
        .iter_mut()
        .find_map(|item| match item {
            Value::Object(fields) if fields.get("name").and_then(Value::as_text) == Some(name) => {
                Some(fields)
            }
            _ => None,
        })
        .expect("the parameter is there")
}

fn top(file: &mut Value) -> &mut BTreeMap<String, Value> {
    let Value::Object(fields) = file else {
        panic!("a file is an object")
    };
    fields
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

type Mutation = fn(&mut Value);

const MISTAKES: [(&str, Mutation, &str, &str); 25] = [
    (
        "a misspelt parameter",
        |file| {
            parameter(file, "units").insert("name".to_owned(), text("unit"));
        },
        "profile_parameter_unknown",
        "parameters[2].name",
    ),
    (
        "a parameter given twice",
        |file| {
            parameter(file, "units").insert("name".to_owned(), text("cut_sew_swap"));
        },
        "profile_parameter_repeated",
        "parameters[8].name",
    ),
    (
        "a value on an unknown",
        |file| {
            parameter(file, "units").insert("value".to_owned(), text("cm"));
        },
        "profile_state_conflict",
        "parameters[units].value",
    ),
    (
        "an unknown with no way to an answer",
        |file| {
            parameter(file, "units").remove("resolve");
        },
        "profile_state_conflict",
        "parameters[units].resolve",
    ),
    (
        "a default on a known",
        |file| {
            parameter(file, "cut_sew_swap").insert("default".to_owned(), Value::Bool(true));
        },
        "profile_state_conflict",
        "parameters[cut_sew_swap].default",
    ),
    (
        "a known with no value",
        |file| {
            parameter(file, "cut_sew_swap").remove("value");
        },
        "profile_state_conflict",
        "parameters[cut_sew_swap].value",
    ),
    (
        "an effect on a known",
        |file| {
            parameter(file, "cut_sew_swap")
                .insert("artifact_effect".to_owned(), text("blocks_all"));
        },
        "profile_state_conflict",
        "parameters[cut_sew_swap].artifact_effect",
    ),
    (
        "a preference that says nothing of where it came from",
        |file| {
            parameter(file, "cut_sew_swap").insert("state".to_owned(), text("preference"));
        },
        "profile_state_conflict",
        "parameters[cut_sew_swap].provenance",
    ),
    (
        "a value on a choice",
        |file| {
            parameter(file, "cut_sew_swap").insert("state".to_owned(), text("choice"));
        },
        "profile_state_conflict",
        "parameters[cut_sew_swap].value",
    ),
    (
        "a derived value, with no formula to derive it",
        |file| {
            parameter(file, "cut_sew_swap").insert("state".to_owned(), text("derived"));
        },
        "profile_state_unavailable",
        "parameters[cut_sew_swap].state",
    ),
    (
        "a value the domain does not list",
        |file| {
            parameter(file, "spline_policy").insert("value".to_owned(), text("explode"));
        },
        "profile_value_outside_domain",
        "parameters[spline_policy].value",
    ),
    (
        "a domain nothing understands",
        |file| {
            parameter(file, "units").insert(
                "domain".to_owned(),
                Value::List(vec![text("mm"), text("furlong")]),
            );
        },
        "profile_token_unknown",
        "parameters[units].domain[1]",
    ),
    (
        "the wrong type for a parameter",
        |file| {
            parameter(file, "max_cutting_width_mm").insert("type".to_owned(), text("bool"));
        },
        "profile_type_mismatch",
        "parameters[max_cutting_width_mm].type",
    ),
    (
        "a transformation with no stage",
        |file| {
            parameter(file, "shrinkage_xy_pct").remove("transformation_stage");
        },
        "profile_stage_wrong",
        "parameters[shrinkage_xy_pct].transformation_stage",
    ),
    (
        "a transformation at a stage of its own",
        |file| {
            parameter(file, "shrinkage_xy_pct")
                .insert("transformation_stage".to_owned(), text("before_grading"));
        },
        "profile_stage_wrong",
        "parameters[shrinkage_xy_pct].transformation_stage",
    ),
    (
        "a stage on something that is not a transformation",
        |file| {
            parameter(file, "cut_sew_swap").insert(
                "transformation_stage".to_owned(),
                text("post_grade_pre_export"),
            );
        },
        "profile_stage_wrong",
        "parameters[cut_sew_swap].transformation_stage",
    ),
    (
        "a width that is not above zero",
        |file| {
            parameter(file, "max_cutting_width_mm").insert("value".to_owned(), Value::Int(0));
        },
        "profile_field_malformed",
        "parameters[max_cutting_width_mm].value",
    ),
    (
        "a notch shape nobody names",
        |file| {
            let mut notch = BTreeMap::new();
            notch.insert("code".to_owned(), text("Z"));
            notch.insert("depth_mm".to_owned(), Value::Int(5));
            notch.insert("sample_mm".to_owned(), Value::Int(3));
            parameter(file, "notch_geometry").insert("value".to_owned(), Value::Object(notch));
        },
        "profile_token_unknown",
        "parameters[notch_geometry].value.code",
    ),
    (
        "a pen for no function",
        |file| {
            let pens = BTreeMap::from([("sew".to_owned(), Value::Int(1))]);
            parameter(file, "hpgl_pens").insert("value".to_owned(), Value::Object(pens));
        },
        "profile_field_unknown",
        "parameters[hpgl_pens].value",
    ),
    (
        "a field the schema does not have",
        |file| {
            top(file).insert("verified".to_owned(), Value::Bool(true));
        },
        "profile_field_unknown",
        "profile",
    ),
    (
        "a file of another schema",
        |file| {
            top(file).insert("schema_version".to_owned(), text("3.0"));
        },
        "profile_schema_version",
        "schema_version",
    ),
    (
        "a content version that is not three numbers",
        |file| {
            top(file).insert("content_version".to_owned(), text("1.3"));
        },
        "profile_field_malformed",
        "content_version",
    ),
    (
        "a target nothing registers",
        |file| {
            top(file).insert("accepts".to_owned(), Value::List(vec![text("dxf-r99")]));
        },
        "profile_token_unknown",
        "accepts[0]",
    ),
    (
        "defaults above hard restrictions",
        |file| {
            let order = [
                "default",
                "preference",
                "factory_override",
                "hard_restriction",
            ];
            let list = Value::List(order.map(text).to_vec());
            let composition = BTreeMap::from([("precedence".to_owned(), list)]);
            top(file).insert("composition".to_owned(), Value::Object(composition));
        },
        "profile_precedence_wrong",
        "composition.precedence",
    ),
    (
        "a free-form constraint",
        |file| {
            top(file).insert(
                "constraints_ast".to_owned(),
                Value::List(vec![text("a < b")]),
            );
        },
        "profile_field_malformed",
        "constraints_ast[0]",
    ),
];

const RULES: &str = r#"
[
  {
    "ast_version": 1,
    "id": "prepare-cut",
    "scope": {"artifact": "dxf-astm-num-r13"},
    "status": "hard",
    "provenance": ["factory drawing notes"],
    "template": [
      {"text": "Check "},
      {"label": "max_cutting_width_mm"},
      {"text": " against "},
      {"value_of": "units"}
    ],
    "condition": {
      "op": "implies",
      "if": {
        "op": "all",
        "conditions": [
          {"op": "is", "parameter": "units", "value": "cm"},
          {"op": "one_of", "parameter": "dxf_version_target", "values": ["r13", "r2000"]},
          {"op": "same", "left": "piece_block_required", "right": "cut_sew_swap"}
        ]
      },
      "then": {
        "op": "any",
        "conditions": [
          {"op": "not", "condition": {"op": "is", "parameter": "cut_sew_swap", "value": true}},
          {
            "op": "compare",
            "relation": "le",
            "left": {
              "terms": [{"coefficient": "1/3", "parameter": "max_cutting_width_mm"}],
              "constant": "0.5",
              "unit": "mm"
            },
            "right": {"terms": [], "constant": "9223372036854775807/10", "unit": "mm"}
          }
        ]
      }
    }
  },
  {
    "ast_version": 1,
    "id": "prefer-wide-cut",
    "scope": "profile",
    "status": "soft",
    "provenance": [],
    "template": [{"text": "Aim for a cutting width of 1,520 mm."}],
    "condition": {"op": "is", "parameter": "max_cutting_width_mm", "value": 1520}
  }
]
"#;

fn with_rules(rules: &str) -> Value {
    let mut file = fixture();
    top(&mut file).insert(
        "constraints_ast".to_owned(),
        parse(rules).expect("rule JSON"),
    );
    file
}

#[test]
fn typed_profile_rules_round_trip_and_participate_in_the_content_digest() {
    let profile = Profile::read(&with_rules(RULES), &evidence()).expect("typed rules");
    let first = &profile.rules[0];
    assert_eq!(first.id, "prepare-cut");
    assert_eq!(first.status, Status::Hard);
    assert_eq!(first.scope, Scope::Artifact("dxf-astm-num-r13".to_owned()));
    assert_eq!(first.provenance, ["factory drawing notes"]);
    assert_eq!(
        first.template[1],
        TemplatePart::Label("max_cutting_width_mm".to_owned())
    );
    assert!(matches!(first.condition, Expr::Implies(_, _)));
    assert_eq!(profile.rules[1].status, Status::Soft);
    assert_eq!(profile.rules[1].scope, Scope::Profile);
    let units = profile
        .parameters
        .iter()
        .find(|field| field.name == "units")
        .expect("units");
    assert_eq!(units.state, State::Unknown);
    assert!(units.value.is_none());

    let canonical = profile.to_value().to_text();
    assert_eq!(
        profile.to_value(),
        with_rules(&RULES.replace("\"0.5\"", "\"1/2\""))
    );
    assert!(canonical.contains("\"constant\": \"1/2\""));
    assert!(canonical.contains("\"constant\": \"9223372036854775807/10\""));
    let again = Profile::read(&parse(&canonical).expect("canonical JSON"), &evidence())
        .expect("round trip");
    assert_eq!(again, profile);
    assert_eq!(again.to_value().to_text(), canonical);

    let earlier = Profile::from_value(&fixture()).expect("legacy profile");
    assert!(earlier.rules.is_empty());
    assert_ne!(profile.content_digest(), earlier.content_digest());
    assert!(check_succession(&earlier, &profile).is_err());
}

#[test]
fn rule_refusals_point_to_each_invalid_field() {
    for (before, after, code, field) in [
        (
            "\"ast_version\": 1,",
            "\"ast_version\": 2,",
            "profile_constraint_version",
            "constraints_ast[0].ast_version",
        ),
        (
            "\"prefer-wide-cut\"",
            "\"prepare-cut\"",
            "profile_constraint_duplicate",
            "constraints_ast[1].id",
        ),
        (
            "\"artifact\": \"dxf-astm-num-r13\"",
            "\"artifact\": \"dxf-r99\"",
            "profile_constraint_scope",
            "constraints_ast[0].scope.artifact",
        ),
        (
            "\"label\": \"max_cutting_width_mm\"",
            "\"label\": \"width\"",
            "profile_constraint_parameter",
            "constraints_ast[0].template[1].label",
        ),
        (
            "\"parameter\": \"units\", \"value\": \"cm\"",
            "\"parameter\": \"units\", \"value\": true",
            "profile_constraint_type",
            "constraints_ast[0].condition.if.conditions[0].value",
        ),
        (
            "\"r13\", \"r2000\"",
            "\"r13\", \"r99\"",
            "profile_constraint_type",
            "constraints_ast[0].condition.if.conditions[1].values[1]",
        ),
        (
            "\"op\": \"compare\"",
            "\"op\": \"guess\"",
            "profile_constraint_operator",
            "constraints_ast[0].condition.then.conditions[1].op",
        ),
        (
            "\"9223372036854775807/10\", \"unit\": \"mm\"",
            "\"9223372036854775807/10\", \"unit\": \"cm\"",
            "profile_constraint_units",
            "constraints_ast[0].condition.then.conditions[1]",
        ),
    ] {
        let changed = RULES.replacen(before, after, 1);
        assert_ne!(changed, RULES, "{before}");
        let errors = refused(&with_rules(&changed));
        assert!(
            errors
                .iter()
                .any(|error| error.code == code && error.field == field),
            "{errors:?}"
        );
    }
}

#[test]
fn nested_rules_are_checked_before_recursing_beyond_the_profile_limit() {
    let rule = r#"{"op": "is", "parameter": "max_cutting_width_mm", "value": 1520}"#;
    let nested = |levels| {
        let condition = (0..levels).fold(rule.to_owned(), |inner, _| {
            format!(r#"{{"op": "not", "condition": {inner}}}"#)
        });
        with_rules(&RULES.replace(rule, &condition))
    };
    assert!(Profile::from_value(&nested(28)).is_ok());
    let errors = refused(&nested(29));
    assert!(errors.iter().any(|error| {
        error.code == "profile_constraint_depth"
            && error.field.starts_with("constraints_ast[1].condition")
    }));
}

#[test]
fn explanations_show_factory_labels_and_only_current_values() {
    let mut file = with_rules(
        r#"
    [{
        "ast_version": 1,
        "id": "export-settings",
        "scope": "profile",
        "status": "hard",
        "provenance": [],
        "template": [
            {"text": "The "}, {"label": "units"}, {"text": " are "},
            {"value_of": "units"}, {"text": ". The "},
            {"label": "max_cutting_width_mm"}, {"text": " is "},
            {"value_of": "max_cutting_width_mm"}, {"text": "."}
        ],
        "condition": {"op": "is", "parameter": "units", "value": "cm"}
    }]
    "#,
    );
    let unknown = Profile::read(&file, &evidence()).expect("profile with unknown units");
    let digest = unknown.content_digest();
    assert_eq!(
        unknown.explain_rule("export-settings").as_deref(),
        Some("The export units are not known. The maximum cutting width is 1520 mm.")
    );
    assert_eq!(unknown.content_digest(), digest);
    assert_eq!(unknown.explain_rule("missing"), None);

    let units = parameter(&mut file, "units");
    units.insert("state".to_owned(), text("known"));
    units.insert("value".to_owned(), text("cm"));
    units.remove("default");
    units.remove("resolve");
    units.remove("artifact_effect");
    let mut known = Profile::read(&file, &evidence()).expect("profile with known units");
    assert_eq!(
        known.explain_rule("export-settings").as_deref(),
        Some("The export units are centimetres. The maximum cutting width is 1520 mm.")
    );
    known
        .parameters
        .retain(|parameter| parameter.name != "units");
    assert_eq!(known.explain_rule("export-settings"), None);
}

const TARGET: &str = "dxf-astm-num-r13";

#[test]
fn a_boolean_domain_controls_candidate_order_and_keeps_unknown_facts_open() {
    let mut file = fixture();
    let swap = parameter(&mut file, "cut_sew_swap");
    swap.insert("state".to_owned(), text("choice"));
    swap.remove("value");
    swap.insert(
        "domain".to_owned(),
        Value::List(vec![Value::Bool(true), Value::Bool(false)]),
    );
    let profile = Profile::read(&file, &evidence()).expect("Boolean choice domain");
    let outcome = profile
        .check_artifact_candidates(
            TARGET,
            &["cut_sew_swap"],
            Limits::default(),
            1,
            |solution| {
                assert_eq!(solution.selections[0].value, Operand::Bool(true));
                Ok(())
            },
        )
        .expect("solve Boolean choice");
    assert!(matches!(outcome, CandidateOutcome::Accepted { .. }));

    let swap = parameter(&mut file, "cut_sew_swap");
    swap.insert("state".to_owned(), text("unknown"));
    swap.insert("resolve".to_owned(), text("ask_human"));
    swap.insert("domain".to_owned(), Value::List(vec![Value::Bool(true)]));
    let profile = Profile::read(&file, &evidence()).expect("narrow Boolean fact");
    let outcome = profile
        .check_artifact_candidates(TARGET, &["cut_sew_swap"], Limits::default(), 1, |_| {
            panic!("an unknown must not reach geometry")
        })
        .expect("check open fact");
    let CandidateOutcome::Discrete(resolution) = outcome else {
        panic!("{outcome:?}");
    };
    let Outcome::Satisfied(solution) = resolution.outcome else {
        panic!("{resolution:?}");
    };
    assert!(solution.selections.is_empty());
    assert_eq!(solution.open_facts[0].name, "cut_sew_swap");
    assert_eq!(solution.open_facts[0].feasible, [Operand::Bool(true)]);
}

const METRIC_RULE: &str = r#"
[{
    "ast_version": 1,
    "id": "metric-dxf",
    "scope": {"artifact": "dxf-astm-num-r13"},
    "status": "hard",
    "provenance": [],
    "template": [{"label": "units"}, {"text": " must be centimetres."}],
    "condition": {"op": "is", "parameter": "units", "value": "cm"}
}]
"#;

#[test]
fn profile_solving_scopes_rules_and_keeps_unknown_facts_open() {
    let profile = Profile::read(&with_rules(METRIC_RULE), &evidence()).expect("profile");
    let digest = profile.content_digest();
    let solved = profile
        .solve_constraints(Some(TARGET), Limits::default())
        .expect("solve");
    let Outcome::Satisfied(result) = &solved.outcome else {
        panic!("{solved:?}")
    };
    let units = result
        .open_facts
        .iter()
        .find(|fact| fact.name == "units")
        .expect("open export units");
    assert_eq!(units.field, "parameters[units]");
    assert_eq!(units.feasible, [Operand::Symbol("cm".to_owned())]);
    assert!(result
        .selections
        .iter()
        .all(|selection| selection.name != "units"));
    assert_eq!(
        solved.explanations,
        ["The value for export units is not known. Feasible answers are centimetres."]
    );
    assert_eq!(
        profile
            .solve_constraints(Some(TARGET), Limits::default())
            .expect("repeat"),
        solved
    );
    assert_eq!(profile.content_digest(), digest);

    let other = profile
        .solve_constraints(Some("pdf-a0"), Limits::default())
        .expect("PDF has no unit rule");
    let Outcome::Satisfied(result) = other.outcome else {
        panic!("{other:?}")
    };
    assert_eq!(
        result.open_facts[0].feasible,
        [
            Operand::Symbol("mm".to_owned()),
            Operand::Symbol("cm".to_owned())
        ]
    );
    assert!(matches!(
        profile
            .solve_constraints(Some(TARGET), Limits { max_steps: 0 })
            .expect("reached solver")
            .outcome,
        Outcome::Unknown { .. }
    ));
    assert_eq!(
        profile.solve_constraints(Some("dxf-r99"), Limits::default()),
        Err(ProfileSolveError::TargetNotAccepted("dxf-r99".to_owned()))
    );
}

#[test]
fn a_profile_conflict_names_the_field_and_rule() {
    let mut file = with_rules(METRIC_RULE);
    let units = parameter(&mut file, "units");
    units.insert("state".to_owned(), text("known"));
    units.insert("value".to_owned(), text("mm"));
    units.remove("default");
    units.remove("resolve");
    units.remove("artifact_effect");
    let profile = Profile::read(&file, &evidence()).expect("profile");
    let solved = profile
        .solve_constraints(Some(TARGET), Limits::default())
        .expect("run constraint solver");
    let Outcome::ProvenUnsatisfiable(conflict) = solved.outcome else {
        panic!("{solved:?}")
    };
    assert!(conflict.core.iter().any(
        |entry| matches!(entry, CoreItem::Fact { field, .. } if field == "parameters[units]")
    ));
    assert!(conflict.core.iter().any(|entry| matches!(entry, CoreItem::Rule { id, fields } if id == "metric-dxf" && fields == &["parameters[units]"])));
    assert!(solved
        .explanations
        .iter()
        .any(|line| line == "The recorded value for export units is millimetres."));
    assert!(solved
        .explanations
        .iter()
        .any(|line| line == "export units must be centimetres."));
}

#[test]
fn unbounded_unknowns_remain_open_until_their_domain_is_needed() {
    let rules = METRIC_RULE.replace(
        r#""parameter": "units", "value": "cm""#,
        r#""parameter": "max_cutting_width_mm", "value": 1520"#,
    );
    let mut file = with_rules(&rules);
    let width = parameter(&mut file, "max_cutting_width_mm");
    width.insert("state".to_owned(), text("unknown"));
    width.insert("resolve".to_owned(), text("ask_human"));
    width.remove("value");
    let profile = Profile::read(&file, &evidence()).expect("profile");
    let for_pdf = profile
        .solve_constraints(Some("pdf-a0"), Limits::default())
        .expect("width rule is outside this scope");
    assert_eq!(
        for_pdf.unresolved_unbounded_fields,
        ["parameters[max_cutting_width_mm]"]
    );
    assert_eq!(
        profile.solve_constraints(Some(TARGET), Limits::default()),
        Err(ProfileSolveError::MissingFiniteDomain(
            "parameters[max_cutting_width_mm]".to_owned()
        ))
    );
}

#[test]
fn profile_solver_preserves_arithmetic_failure_as_its_own_outcome() {
    let mut file = with_rules(
        r#"
    [{
        "ast_version": 1,
        "id": "width-overflow",
        "scope": "profile",
        "status": "hard",
        "provenance": [],
        "template": [{"label": "max_cutting_width_mm"}],
        "condition": {
            "op": "compare",
            "relation": "gt",
            "left": {"terms": [
                {"parameter": "max_cutting_width_mm", "coefficient": 9223372036854775807},
                {"parameter": "max_cutting_width_mm", "coefficient": 9223372036854775807},
                {"parameter": "max_cutting_width_mm", "coefficient": 9223372036854775807}
            ], "constant": 0},
            "right": {"terms": [], "constant": 0}
        }
    }]
    "#,
    );
    parameter(&mut file, "max_cutting_width_mm").insert("value".to_owned(), Value::Int(i64::MAX));
    let profile = Profile::read(&file, &evidence()).expect("profile");
    let result = profile
        .solve_constraints(None, Limits::default())
        .expect("reached solver");
    assert_eq!(
        result.outcome,
        Outcome::NumericallyFailed {
            rule: "width-overflow".to_owned(),
            fields: vec!["parameters[max_cutting_width_mm]".to_owned()],
        }
    );
}

fn profile_with_width_choice() -> Profile {
    let mut file = fixture();
    let units = parameter(&mut file, "units");
    units.insert("state".to_owned(), text("known"));
    units.insert("value".to_owned(), text("cm"));
    units.remove("default");
    units.remove("resolve");
    units.remove("artifact_effect");
    let width = parameter(&mut file, "max_cutting_width_mm");
    width.insert("state".to_owned(), text("choice"));
    width.insert(
        "domain".to_owned(),
        Value::List(vec![Value::Int(1000), Value::Int(1520)]),
    );
    width.remove("value");
    Profile::read(&file, &evidence()).expect("profile with two possible cutting widths")
}

fn width_rejection() -> GeometryRejection {
    GeometryRejection {
        fields: vec!["parameters[max_cutting_width_mm]".to_owned()],
        message: "The pattern does not fit this cutting width.".to_owned(),
    }
}

#[test]
fn geometry_can_reject_one_assignment_and_accept_the_next() {
    let profile = profile_with_width_choice();
    let mut tried = Vec::new();
    let result = profile
        .check_candidates(None, Limits::default(), 2, |solution| {
            let width = solution
                .selections
                .iter()
                .find(|selection| selection.name == "max_cutting_width_mm")
                .expect("cutting width");
            tried.push(width.value.clone());
            if width.value == Operand::Number(Rational::int(1520)) {
                Ok(())
            } else {
                Err(width_rejection())
            }
        })
        .expect("geometry search");
    let CandidateOutcome::Accepted {
        resolution,
        rejected,
    } = result
    else {
        panic!("{result:?}")
    };
    assert!(matches!(resolution.outcome, Outcome::Satisfied(_)));
    assert_eq!(
        tried,
        [
            Operand::Number(Rational::int(1000)),
            Operand::Number(Rational::int(1520))
        ]
    );
    assert_eq!(rejected, [width_rejection()]);
}

#[test]
fn artifact_candidate_retries_ignore_an_unknown_outside_the_selected_target() {
    let mut file = with_rules(METRIC_RULE);
    let width = parameter(&mut file, "max_cutting_width_mm");
    width.insert("state".to_owned(), text("choice"));
    width.insert(
        "domain".to_owned(),
        Value::List(vec![Value::Int(1000), Value::Int(1520)]),
    );
    width.remove("value");
    let profile = Profile::read(&file, &evidence()).expect("scoped profile");
    let limits = Limits::default();
    assert!(matches!(
        profile
            .check_candidates(Some("pdf-a0"), limits, 2, |_| Ok(()))
            .expect("full profile"),
        CandidateOutcome::Discrete(_)
    ));
    let fields = ["max_cutting_width_mm"];
    let mut checked = Vec::new();
    let pdf = profile
        .check_artifact_candidates("pdf-a0", &fields, limits, 2, |solution| {
            assert_eq!(solution.selections.len(), 1);
            let selection = &solution.selections[0];
            assert_eq!(selection.name, fields[0]);
            assert!(solution.open_facts.is_empty());
            checked.push(selection.value.clone());
            if selection.value == Operand::Number(Rational::int(1520)) {
                Ok(())
            } else {
                Err(width_rejection())
            }
        })
        .expect("scoped PDF candidates");
    assert!(matches!(pdf, CandidateOutcome::Accepted { .. }));
    assert_eq!(
        checked,
        [
            Operand::Number(Rational::int(1000)),
            Operand::Number(Rational::int(1520))
        ]
    );

    let mut called = false;
    let dxf = profile
        .check_artifact_candidates(TARGET, &fields, limits, 2, |_| {
            called = true;
            Ok(())
        })
        .expect("scoped DXF candidates");
    let CandidateOutcome::Discrete(result) = dxf else {
        panic!("{dxf:?}")
    };
    let Outcome::Satisfied(solution) = result.outcome else {
        panic!("{result:?}")
    };
    assert_eq!(solution.open_facts[0].name, "units");
    assert!(!called);
}

#[test]
fn profile_wide_conditions_apply_without_pulling_diagnostic_values_into_the_solve() {
    let mut file = with_rules(
        r#"
    [{
        "ast_version": 1,
        "id": "r12-only",
        "scope": "profile",
        "status": "hard",
        "provenance": [],
        "template": [{"text": "This profile requires R12. Width is "}, {"value_of": "max_cutting_width_mm"}, {"text": " and units are "}, {"value_of": "units"}],
        "condition": {"op": "is", "parameter": "dxf_version_target", "value": "r12"}
    }]
    "#,
    );
    let width = parameter(&mut file, "max_cutting_width_mm");
    width.insert("state".to_owned(), text("unknown"));
    width.insert("resolve".to_owned(), text("ask_human"));
    width.remove("value");
    let profile = Profile::read(&file, &evidence()).expect("profile-wide requirement");
    let fields = ["cut_sew_swap"];
    let limits = Limits::default();
    let stopped = profile
        .check_artifact_candidates("pdf-a0", &fields, limits, 1, |_| Ok(()))
        .expect("diagnostic width has no solver domain");
    let CandidateOutcome::Discrete(result) = stopped else {
        panic!("{stopped:?}")
    };
    assert!(matches!(result.outcome, Outcome::ProvenUnsatisfiable(_)));
    assert!(result.unresolved_unbounded_fields.is_empty());
    assert!(result
        .explanations
        .iter()
        .any(|explanation| explanation.contains("Width is not known and units are not known")));
    assert_eq!(
        profile.check_artifact_candidates(
            "pdf-a0",
            &["min_knife_radius_mm"],
            limits,
            1,
            |_| Ok(())
        ),
        Err(ProfileSolveError::MissingArtifactField(
            "parameters[min_knife_radius_mm]".to_owned()
        ))
    );
}

fn drawn_pattern(name: &str, cut: Vec<Point>, sew: Vec<Point>, grain: Line) -> Pattern {
    let piece = DrawnPiece {
        name: name.to_owned(),
        size: "M".to_owned(),
        quantity: 1,
        cut,
        sew,
        grain,
        internal: vec![],
        marks: vec![],
        labels: vec![],
        closures: vec![],
        grade_points: vec![],
    };
    Pattern {
        style: "Example".to_owned(),
        design: "Panel".to_owned(),
        revision: "1".to_owned(),
        pieces: vec![piece],
        seams: vec![],
        repairs: vec![],
        fits: vec![],
        pockets: vec![],
        buttons: vec![],
    }
}

#[test]
fn factory_width_checks_the_offset_boundary_across_the_grain() {
    let point = |x, y| Point::new(x, y).expect("fixture point");
    let corners = [
        point(0, 0),
        point(1_200_000, 1_600_000),
        point(464_000, 2_152_000),
        point(-736_000, 552_000),
    ];
    let net = Outline::new(
        corners
            .iter()
            .copied()
            .zip(corners.iter().copied().cycle().skip(1))
            .map(|(from, to)| Curve::Line { from, to })
            .collect(),
    )
    .expect("rotated rectangle");
    let cut = net
        .offset(
            &[Allowance {
                width: 300_000,
                corner: Corner::Miter,
            }; 4],
            1,
        )
        .expect("cut boundary");
    let mut pattern = drawn_pattern(
        "Rotated panel",
        cut.points().to_vec(),
        net.polyline(1),
        Line {
            from: corners[0],
            to: corners[1],
        },
    );
    assert_eq!(pattern.pieces[0].across_grain_width(), Some(1_520_000));
    let profile = profile_with_width_choice();
    let result = profile
        .check_candidates(None, Limits::default(), 2, |solution| {
            check_cutting_width(solution, &pattern)
        })
        .expect("candidate search");
    let CandidateOutcome::Accepted {
        resolution,
        rejected,
    } = result
    else {
        panic!("{result:?}")
    };
    assert_eq!(
        rejected,
        [GeometryRejection {
            fields: vec!["parameters[max_cutting_width_mm]".to_owned()],
            message: "Rotated panel spans 1520 mm across its grain. The maximum cutting width is 1000 mm."
                .to_owned(),
        }]
    );
    let Outcome::Satisfied(mut solution) = resolution.outcome else {
        panic!("{resolution:?}");
    };
    let width = solution
        .selections
        .iter_mut()
        .find(|selection| selection.name == "max_cutting_width_mm")
        .expect("resolved width");
    assert_eq!(width.value, Operand::Number(Rational::int(1520)));
    width.value = Operand::Number(parse_decimal("1519.9999").expect("fractional width"));
    assert!(check_cutting_width(&solution, &pattern).is_err());
    pattern.pieces[0].grain.to = pattern.pieces[0].grain.from;
    let unmeasurable = check_cutting_width(&solution, &pattern).expect_err("no grain direction");
    assert_eq!(unmeasurable.fields, ["parameters[max_cutting_width_mm]"]);
    assert!(unmeasurable.message.contains("directed grainline"));
}

fn profile_with_knife_choices() -> Profile {
    let file = parse(
        r#"{
          "profile_id":"knife-example","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"example","product":"cutter","version_range":["1.x"]},
          "accepts":["dxf-aama-named"],
          "parameters":[{"name":"min_knife_radius_mm","type":"f32","domain":[6,5],"state":"choice"}],
          "constraints_ast":[],
          "composition":{"precedence":["hard_restriction","factory_override","preference","default"]}
        }"#,
    )
    .expect("profile input");
    Profile::from_value(&file).expect("profile with knife radius choices")
}

#[test]
fn factory_knife_radius_checks_sampled_bends_and_keeps_corners() {
    let point = |x, y| Point::new(x, y).expect("fixture point");
    // Three exact points on a 5 mm circle. The turn at the middle point is under half a radian.
    let round = vec![point(5_000, 0), point(4_800, 1_400), point(4_000, 3_000)];
    let grain = Line {
        from: point(0, 0),
        to: point(0, 1_000),
    };
    let mut pattern = drawn_pattern("Curved panel", round.clone(), round, grain);
    let profile = profile_with_knife_choices();
    assert_eq!(
        Profile::from_value(&profile.to_value()),
        Ok(profile.clone())
    );
    let result = profile
        .check_candidates(None, Limits::default(), 2, |solution| {
            check_knife_radius(solution, &pattern)
        })
        .expect("candidate search");
    let CandidateOutcome::Accepted { rejected, .. } = result else {
        panic!("{result:?}");
    };
    assert_eq!(
        rejected,
        [GeometryRejection {
            fields: vec!["parameters[min_knife_radius_mm]".to_owned()],
            message: "Curved panel has a sampled cut bend of radius 5 mm. The minimum knife radius is 6 mm."
                .to_owned(),
        }]
    );

    let without_limit = profile_with_width_choice()
        .check_candidates(None, Limits::default(), 1, |solution| {
            check_knife_radius(solution, &pattern)
        })
        .expect("no limit");
    assert!(matches!(without_limit, CandidateOutcome::Accepted { .. }));
    pattern.pieces[0].cut = vec![
        point(0, 0),
        point(5_000, 0),
        point(5_000, 5_000),
        point(0, 5_000),
    ];
    let square = profile
        .check_candidates(None, Limits::default(), 1, |solution| {
            check_knife_radius(solution, &pattern)
        })
        .expect("square");
    assert!(matches!(
        square,
        CandidateOutcome::Accepted { rejected, .. } if rejected.is_empty()
    ));
}

#[test]
fn factory_knife_radius_distinguishes_same_vertices_from_a_curve_or_lines() {
    let point = |x, y| Point::new(x, y).expect("fixture point");
    let from = point(5_000, 0);
    let to = point(-5_000, 0);
    let curved = Outline::new(vec![
        Curve::Arc {
            from,
            through: point(0, 5_000),
            to,
        },
        Curve::Line { from: to, to: from },
    ])
    .expect("closed semicircle");
    let tolerance = 1_000;
    let vertices = curved.polyline(tolerance);
    let angled = Outline::new(
        vertices
            .iter()
            .copied()
            .zip(vertices.iter().copied().cycle().skip(1))
            .map(|(from, to)| Curve::Line { from, to })
            .collect(),
    )
    .expect("same vertices drawn with lines");
    let allowance = Allowance {
        width: 0,
        corner: Corner::Miter,
    };
    let curved_cut = curved
        .offset(&[allowance; 2], tolerance)
        .expect("curved cut");
    let angled_cut = angled
        .offset(&vec![allowance; vertices.len()], tolerance)
        .expect("angled cut");
    assert_eq!(curved_cut.points(), angled_cut.points());
    assert_eq!(curved_cut.minimum_circular_radius(), Some(5_000));
    assert_eq!(angled_cut.minimum_circular_radius(), None);
    let solution = profile_with_knife_choices()
        .solve_constraints(None, Limits::default())
        .expect("a solvable profile");
    let Outcome::Satisfied(solution) = solution.outcome else {
        panic!("{solution:?}");
    };
    let rejection =
        check_offset_knife_radius(&solution, "Arc", &curved_cut).expect_err("5 mm under 6 mm");
    assert_eq!(rejection.fields, ["parameters[min_knife_radius_mm]"]);
    assert!(rejection
        .message
        .contains("circular cut bend of radius 5 mm"));
    assert_eq!(
        check_offset_knife_radius(&solution, "Polygon", &angled_cut),
        Ok(())
    );
}

#[test]
fn factory_knife_radius_checks_the_cubic_interior_even_after_coarse_flattening() {
    let point = |x, y| Point::new(x, y).expect("fixture point");
    let line = |from, to| Curve::Line { from, to };
    let a = point(-3_000, 0);
    let b = point(3_000, 0);
    let c = point(3_000, 9_000);
    let d = point(-3_000, 9_000);
    // This cubic is a degree-elevated parabola with a radius of 3 mm at its midpoint.
    let curved = Outline::new(vec![
        Curve::Cubic {
            from: a,
            first: point(-1_000, -2_000),
            second: point(1_000, -2_000),
            to: b,
        },
        line(b, c),
        line(c, d),
        line(d, a),
    ])
    .expect("closed curved boundary");
    let straight = Outline::new(vec![line(a, b), line(b, c), line(c, d), line(d, a)])
        .expect("closed rectangle");
    let allowance = |width| {
        [Allowance {
            width,
            corner: Corner::Miter,
        }; 4]
    };
    let tolerance = 2_500;
    let cut = curved.offset(&allowance(0), tolerance).expect("cubic cut");
    let corners = straight
        .offset(&allowance(0), tolerance)
        .expect("rectangular cut");
    assert_eq!(cut.points(), corners.points());
    assert_eq!(cut.minimum_cubic_radius(), Some(3_000));
    assert_eq!(corners.minimum_cubic_radius(), None);
    let grown = curved
        .offset(&allowance(2_000), tolerance)
        .expect("cubic allowance");
    assert_eq!(grown.minimum_cubic_radius(), Some(5_000));

    let profile = profile_with_knife_choices();
    let result = profile
        .check_candidates(None, Limits::default(), 2, |solution| {
            check_offset_knife_radius(solution, "Parabolic cut", &grown)
        })
        .expect("radius candidate search");
    let CandidateOutcome::Accepted { rejected, .. } = result else {
        panic!("{result:?}");
    };
    let [rejection] = rejected.as_slice() else {
        panic!("{rejected:?}");
    };
    assert_eq!(rejection.fields, ["parameters[min_knife_radius_mm]"]);
    assert!(rejection.message.contains("cubic cut bend of radius 5 mm"));
}

#[test]
fn factory_boundary_checks_distinguish_gaps_crossings_and_overlaps() {
    let point = |x, y| Point::new(x, y).expect("fixture point");
    let line = |from, to| Curve::Line { from, to };
    let a = point(0, 0);
    let b = point(10_000, 0);
    let c = point(10_000, 10_000);
    let d = point(0, 10_000);
    let fields = ["parameters[seam_allowance_policy]".to_owned()];
    let mut curves = [line(a, b), line(b, c), line(c, d), line(d, a)];
    assert_eq!(check_curve_continuity("Panel", &curves, &fields), Ok(()));
    assert_eq!(
        check_cut_intersections("Panel", &[a, b, c, d], &fields),
        Ok(())
    );

    curves[1] = line(point(10_000, 1), c);
    let join = check_curve_continuity("Panel", &curves, &fields).expect_err("one-micron gap");
    assert_eq!(join.fields, fields);
    assert!(join.message.contains("curve 1 starts at (10000, 1)"));
    curves[1] = line(b, c);
    curves[3] = line(d, point(0, 1));
    let wrap =
        check_curve_continuity("Panel", &curves, &fields).expect_err("gap across the closure");
    assert!(wrap.message.contains("curve 0 starts at (0, 0)"));

    for (cut, positions) in [
        (vec![a, c, b, d], "segments 0 and 2"),
        (vec![a, b, point(5_000, 0), c, d], "segments 0 and 1"),
        (vec![a, b, c, point(5_000, 0), d], "segments 0 and 2"),
    ] {
        let crossing = check_cut_intersections("Panel", &cut, &fields).expect_err("intersects");
        assert_eq!(crossing.fields, fields);
        assert!(crossing
            .message
            .contains("Panel has a self-intersecting cut boundary"));
        assert!(crossing.message.contains(positions));
    }
}

#[test]
fn geometry_exhaustion_and_limits_preserve_the_original_discrete_result() {
    let profile = profile_with_width_choice();
    let initial = profile
        .solve_constraints(None, Limits::default())
        .expect("initial solve");
    let Outcome::Satisfied(solution) = &initial.outcome else {
        panic!("{initial:?}")
    };
    for (limits, attempts, expected, rejection_count) in [
        (Limits::default(), 3, CandidateStop::NoAlternative, 2),
        (Limits::default(), 1, CandidateStop::AttemptLimit, 1),
        (
            Limits {
                max_steps: solution.steps,
            },
            3,
            CandidateStop::SolverLimit,
            1,
        ),
    ] {
        let result = profile
            .check_candidates(None, limits, attempts, |_| Err(width_rejection()))
            .expect("geometry search");
        let CandidateOutcome::Stopped {
            original,
            rejected,
            reason,
        } = result
        else {
            panic!("{result:?}")
        };
        assert_eq!(original.outcome, initial.outcome);
        assert_eq!(reason, expected);
        assert_eq!(rejected.len(), rejection_count);
    }
}

#[test]
fn unresolved_facts_do_not_reach_the_geometry_checker() {
    let unknown =
        Profile::read(&fixture(), &evidence()).expect("profile with unknown export units");
    let result = unknown
        .check_candidates(None, Limits::default(), 2, |_| {
            panic!("requires observation first")
        })
        .expect("discrete outcome");
    let CandidateOutcome::Discrete(resolution) = result else {
        panic!("{result:?}")
    };
    assert!(
        matches!(resolution.outcome, Outcome::Satisfied(solution) if !solution.open_facts.is_empty())
    );
}

fn refused(file: &Value) -> Vec<Refusal> {
    Profile::read(file, &evidence()).expect_err("this is refused")
}

#[test]
fn each_mistake_is_refused_by_its_code_and_names_the_field_to_fix() {
    for (what, change, code, field) in MISTAKES {
        let mut file = fixture();
        change(&mut file);
        let refusals = refused(&file);
        assert!(
            refusals
                .iter()
                .any(|refusal| refusal.code == code && refusal.field == field),
            "{what}: {refusals:?}"
        );
    }
}

#[test]
fn a_dangling_evidence_reference_is_refused_and_names_the_field() {
    let refusals = Profile::read(&fixture(), &BTreeSet::from(["ev:2026-07-14".to_owned()]))
        .expect_err("one reference points at nothing");
    assert_eq!(refusals.len(), 1);
    assert_eq!(refusals[0].code, "profile_evidence_dangling");
    assert_eq!(
        refusals[0].field,
        "parameters[seam_allowance_policy].evidence[0]"
    );
    assert_eq!(
        refusals[0].message,
        "no evidence record matches this reference"
    );
}

#[test]
fn every_mistake_in_a_file_is_reported_at_once_in_the_order_of_the_file() {
    let mut file = fixture();
    top(&mut file).insert("schema_version".to_owned(), text("3.0"));
    parameter(&mut file, "units").insert("name".to_owned(), text("unit"));
    parameter(&mut file, "cut_sew_swap").remove("value");
    let fields: Vec<String> = refused(&file)
        .into_iter()
        .map(|refusal| refusal.field)
        .collect();
    assert_eq!(
        fields,
        [
            "schema_version",
            "parameters[2].name",
            "parameters[cut_sew_swap].value"
        ]
    );
}

#[test]
fn an_unknown_holds_no_value_and_its_default_is_only_ever_offered() {
    let profile = Profile::read(&fixture(), &evidence()).expect("it validates");
    let units = profile
        .parameters
        .iter()
        .find(|parameter| parameter.name == "units")
        .expect("units");
    assert_eq!(units.state, State::Unknown);
    assert_eq!(units.value, None);
    assert_eq!(units.default, Some(ParamValue::Symbol("cm".to_owned())));
}

#[test]
fn an_unknown_may_have_no_default_because_nothing_should_be_invented() {
    let mut file = fixture();
    parameter(&mut file, "units").remove("default");
    assert!(Profile::read(&file, &evidence()).is_ok());
}

#[test]
fn a_known_with_no_evidence_is_read_and_listed_because_the_roadmaps_example_has_six() {
    let profile = Profile::read(&fixture(), &evidence()).expect("it validates");
    assert_eq!(
        profile.known_without_evidence(),
        [
            "dxf_version_target",
            "spline_policy",
            "shrinkage_xy_pct",
            "max_cutting_width_mm",
            "piece_block_required",
            "cut_sew_swap"
        ]
    );
}

#[test]
fn a_version_range_says_what_it_covers() {
    let profile = Profile::read(&fixture(), &evidence()).expect("it validates");
    for covered in ["13", "13.0", "13.2", "13.2.1"] {
        assert!(profile.system.admits(covered), "{covered}");
    }
    for outside in ["14", "130", "1.13", "12.9"] {
        assert!(!profile.system.admits(outside), "{outside}");
    }
    let mut exact = profile.system.clone();
    exact.version_range = vec!["13.2".to_owned()];
    assert!(exact.admits("13.2"));
    assert!(!exact.admits("13.2.1"));
    assert!(!exact.admits("13"));

    for bad in ["x", "x.13", "13.x.2", "13.", "13 2"] {
        let mut file = fixture();
        let Some(Value::Object(system)) = top(&mut file).get_mut("system") else {
            panic!("a system")
        };
        system.insert("version_range".to_owned(), Value::List(vec![text(bad)]));
        let refusals = refused(&file);
        assert_eq!(refusals[0].field, "system.version_range[0]", "{bad}");
    }
}

#[test]
fn the_content_version_moves_when_the_content_does_and_only_then() {
    let earlier = Profile::read(&fixture(), &evidence()).expect("it validates");

    // Nothing changed, nothing moved.
    assert_eq!(check_succession(&earlier, &earlier), Ok(()));

    // Only the label moved.
    let mut label = fixture();
    top(&mut label).insert("content_version".to_owned(), text("1.3.1"));
    let label = Profile::read(&label, &evidence()).expect("it validates");
    assert_eq!(earlier.content_digest(), label.content_digest());
    let refusal = check_succession(&earlier, &label).expect_err("nothing changed");
    assert_eq!(refusal.code, "profile_version_without_change");

    // Only the content moved.
    let mut content = fixture();
    parameter(&mut content, "cut_sew_swap").insert("value".to_owned(), Value::Bool(true));
    let content = Profile::read(&content, &evidence()).expect("it validates");
    assert_ne!(earlier.content_digest(), content.content_digest());
    let refusal = check_succession(&earlier, &content).expect_err("no new version");
    assert_eq!(refusal.code, "profile_change_without_version");

    // The content moved and the version went down.
    let mut lower = fixture();
    parameter(&mut lower, "cut_sew_swap").insert("value".to_owned(), Value::Bool(true));
    top(&mut lower).insert("content_version".to_owned(), text("1.2.9"));
    let lower = Profile::read(&lower, &evidence()).expect("it validates");
    assert_eq!(
        check_succession(&earlier, &lower)
            .expect_err("it went down")
            .code,
        "profile_change_without_version"
    );

    // Both moved together.
    let mut both = fixture();
    parameter(&mut both, "cut_sew_swap").insert("value".to_owned(), Value::Bool(true));
    top(&mut both).insert("content_version".to_owned(), text("1.4.0"));
    let both = Profile::read(&both, &evidence()).expect("it validates");
    assert_eq!(check_succession(&earlier, &both), Ok(()));

    // Another profile is not a successor at all.
    let mut other = fixture();
    top(&mut other).insert("profile_id".to_owned(), text("another-factory"));
    let other = Profile::read(&other, &evidence()).expect("it validates");
    assert_eq!(
        check_succession(&earlier, &other)
            .expect_err("a different profile")
            .code,
        "profile_identity_changed"
    );
}

#[test]
fn two_spellings_of_one_number_are_one_content() {
    let earlier = Profile::read(&fixture(), &evidence()).expect("it validates");
    let mut spelt = fixture();
    parameter(&mut spelt, "max_cutting_width_mm").insert("value".to_owned(), text("1520.0"));
    let spelt = Profile::read(&spelt, &evidence()).expect("it validates");
    assert_eq!(earlier.content_digest(), spelt.content_digest());
    assert_eq!(earlier.to_value().to_text(), spelt.to_value().to_text());
}

#[test]
fn a_decimal_is_exact_and_has_one_spelling() {
    for (read, written) in [
        ("0.1", "0.1"),
        ("-0.25", "-0.25"),
        ("1520.50", "1520.5"),
        ("2.0", "2"),
        ("0.000001", "0.000001"),
        ("-3", "-3"),
    ] {
        let number = parse_decimal(read).expect(read);
        assert_eq!(decimal_text(number).as_deref(), Some(written), "{read}");
    }
    for refused in [
        "",
        ".5",
        "1.",
        "1.2.3",
        "1e3",
        "+1",
        "0x10",
        "1234567890123456789",
    ] {
        assert_eq!(parse_decimal(refused), None, "{refused}");
    }
}
