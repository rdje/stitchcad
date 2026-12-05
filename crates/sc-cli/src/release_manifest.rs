//! A read-only release manifest preview built from actual production writer results.
use crate::design::Input;
use crate::family::{inputs_at, sizes_of};
use sc_artifacts::Pattern;
use sc_core::command::ArtifactDisposition;
use sc_profiles::State;
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

mod cut;
mod ease;
mod material;
mod notions;
mod package;
mod quote;
mod quote_document;
mod sewing;
pub(super) use cut::{declared_cut_scope, read_cut_instructions};
pub(super) use ease::declared_ease_scope;
pub use material::piece_material_preview;
pub(super) use material::{declared_material_scope, material_sources, read_material_assignment};
pub(super) use notions::notion_scope;
pub(super) use package::{
    artifact_requests, candidate_path, check_candidate, read_candidate_files,
    retain_verified_members, stage_candidate,
};
pub(super) use quote::{
    quote_inventory, quote_issue, quote_order_quantities, quote_pom_chart, QuoteScope,
};
pub(super) use quote_document::render_quote_document;
pub(super) use sewing::{check_attachments, quote_stitch_scope, sewing_scope, stitch_settings};

pub(crate) struct DeclarationScope {
    pub(super) record: Value,
    unresolved: Vec<String>,
}

pub(super) struct ManifestScope {
    pub(super) size_set: Option<Value>,
    pub(super) ease_set: Option<Value>,
    pub(super) materials: Option<DeclarationScope>,
    pub(super) cut_plan: Option<DeclarationScope>,
    pub(super) sewing_accounts: Option<DeclarationScope>,
    pub(super) notions: Option<DeclarationScope>,
}

pub(super) fn declared_size_scope(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
    inputs: &[Input],
) -> Result<Option<Value>, String> {
    if !description.contains_key("sizes") {
        return Ok(None);
    }
    let declared = sizes_of(description)?;
    let mut declared_sizes = Vec::with_capacity(declared.list.len());
    for size in declared.list {
        inputs_at(inputs, &size)?;
        declared_sizes.push(object([
            ("name", Value::Text(size.name)),
            (
                "inputs",
                Value::Object(
                    size.inputs
                        .into_iter()
                        .map(|(name, um)| (name, Value::Int(um)))
                        .collect(),
                ),
            ),
        ]));
    }
    let artifact_sizes: BTreeSet<_> = drawing.pieces.iter().map(|piece| &piece.size).collect();
    if artifact_sizes.iter().any(|&size| size != &declared.sample) {
        return Err("the checked pieces must carry the declared sample size".to_owned());
    }
    Ok(Some(object([
        ("state", text(State::Known.token())),
        ("design_revision", text(&drawing.revision)),
        ("sample", Value::Text(declared.sample)),
        ("declared_sizes", Value::List(declared_sizes)),
        (
            "artifact_sizes",
            Value::List(artifact_sizes.into_iter().map(|size| text(size)).collect()),
        ),
    ])))
}

pub(super) struct ProductionCheck {
    pub(super) policy: BTreeMap<String, Value>,
    pub(super) members: BTreeMap<String, Vec<u8>>,
}

impl ProductionCheck {
    pub(super) fn into_report(mut self) -> Value {
        let files = file_records(core::slice::from_ref(&self));
        self.policy.insert("artifact_hashes".to_owned(), files);
        Value::Object(self.policy)
    }
}

fn file_records(checks: &[ProductionCheck]) -> Value {
    Value::Object(
        checks
            .iter()
            .flat_map(|check| &check.members)
            .map(|(path, bytes)| {
                let record = object([
                    ("sha256", Value::Text(sc_store::sha256_hex(bytes))),
                    (
                        "byte_length",
                        Value::Int(i64::try_from(bytes.len()).unwrap_or(i64::MAX)),
                    ),
                ]);
                (path.clone(), record)
            })
            .collect(),
    )
}

pub(super) fn manifest_preview(
    checks: &[ProductionCheck],
    drawing: &Pattern,
    measurements: Value,
    recipe: &str,
    drafting: &str,
    scope: ManifestScope,
) -> Value {
    let ManifestScope {
        size_set,
        ease_set,
        materials,
        cut_plan,
        sewing_accounts,
        notions,
    } = scope;
    let mut open_sources = Vec::new();
    for (field, scope) in [
        ("inputs.ease_set", &ease_set),
        ("sizes_and_pieces.size_set", &size_set),
    ] {
        if scope.is_none() {
            open_sources.push(field.to_owned());
        }
    }
    for (field, child, declaration_scope) in [
        ("inputs.materials", "assignments", &materials),
        ("sizes_and_pieces.cut_plan", "pieces", &cut_plan),
        (
            "sizes_and_pieces.sewing_accounts",
            "pieces",
            &sewing_accounts,
        ),
        ("sizes_and_pieces.notions", "items", &notions),
    ] {
        if let Some(scope) = declaration_scope {
            open_sources.extend(
                scope
                    .unresolved
                    .iter()
                    .map(|name| format!("{field}.{child}[{name}]")),
            );
        } else {
            open_sources.push(field.to_owned());
        }
    }
    let design_owner = object([
        ("kind", text("design")),
        ("id", text(&drawing.design)),
        ("revision", text(&drawing.revision)),
    ]);
    let mut assumptions: Vec<_> = open_sources
        .into_iter()
        .map(|field| {
            object([
                ("field", Value::Text(field)),
                ("state", text(State::Unknown.token())),
                ("disposition", text(ArtifactDisposition::Block.token())),
                ("owner", design_owner.clone()),
            ])
        })
        .collect();
    let mut sizes: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    for piece in &drawing.pieces {
        sizes.entry(piece.size.clone()).or_default().insert(
            piece.name.clone(),
            object([("cut_quantity", Value::Int(i64::from(piece.quantity)))]),
        );
    }
    let pieces = Value::Object(
        sizes
            .into_iter()
            .map(|(size, pieces)| (size, Value::Object(pieces)))
            .collect(),
    );
    let mut profiles = Vec::with_capacity(checks.len());
    let mut exporters = Vec::with_capacity(checks.len());
    for check in checks {
        let target = if checks.len() > 1 {
            check.policy.get("target")
        } else {
            None
        };
        collect_profile_assumptions(&check.policy, target, &mut assumptions);
        let mut profile = fields(
            &check.policy,
            &[
                "factory_format",
                "factory_candidate_fields",
                "factory_composition",
                "factory_logical_notches",
                "profile_content_sha256",
            ],
        );
        if let Some(target) = target {
            profile.insert("target".to_owned(), target.clone());
        }
        profiles.push(Value::Object(profile));
        exporters.push(exporter_record(&check.policy));
    }
    let exporter_config = if exporters.len() == 1 {
        ("exporter", exporters.pop().unwrap_or(Value::Null))
    } else {
        ("exporters", Value::List(exporters))
    };
    object([
        (
            "design_revision",
            object([
                ("design", text(&drawing.design)),
                ("revision", text(&drawing.revision)),
            ]),
        ),
        (
            "inputs",
            object([
                ("measurements", measurements),
                ("ease_set", ease_set.unwrap_or_else(open)),
                (
                    "materials",
                    materials.map_or_else(open, |scope| scope.record),
                ),
                (
                    "recipe_sha256",
                    Value::Text(sc_store::sha256_hex(recipe.as_bytes())),
                ),
                (
                    "draft_sha256",
                    Value::Text(sc_store::sha256_hex(drafting.as_bytes())),
                ),
            ]),
        ),
        ("resolved_profile_versions", Value::List(profiles)),
        (
            "sizes_and_pieces",
            object([
                ("size_set", size_set.unwrap_or_else(open)),
                ("pieces", pieces),
                ("cut_plan", cut_plan.map_or_else(open, |scope| scope.record)),
                (
                    "sewing_accounts",
                    sewing_accounts.map_or_else(open, |scope| scope.record),
                ),
                ("notions", notions.map_or_else(open, |scope| scope.record)),
            ]),
        ),
        (
            "engine_and_exporter_config",
            object([
                ("engine_version", text(env!("CARGO_PKG_VERSION"))),
                (
                    "canonicalizer_version",
                    text(sc_artifacts::CANONICAL_PATTERN_VERSION),
                ),
                exporter_config,
            ]),
        ),
        ("artifact_hashes", file_records(checks)),
        (
            "validation_results",
            object([
                ("artifact_policy", text("passed")),
                ("package_completeness", text("pending")),
                ("earned_states", Value::List(vec![])),
            ]),
        ),
        ("unresolved_assumptions", Value::List(assumptions)),
        ("approval_binding", object([("kind", text("detached"))])),
    ])
}

fn exporter_record(policy: &BTreeMap<String, Value>) -> Value {
    Value::Object(
        policy
            .iter()
            .filter(|(name, _)| {
                !name.starts_with("factory_")
                    && ![
                        "approval",
                        "design",
                        "design_revision",
                        "profile_content_sha256",
                    ]
                    .contains(&name.as_str())
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    )
}

fn collect_profile_assumptions(
    policy: &BTreeMap<String, Value>,
    target: Option<&Value>,
    assumptions: &mut Vec<Value>,
) {
    let format = policy.get("factory_format").and_then(Value::as_object);
    let mut source = BTreeMap::from([("kind".to_owned(), text("factory_profile"))]);
    if let Some(format) = format {
        for key in ["profile_id", "schema_version", "content_version"] {
            if let Some(value) = format.get(key) {
                source.insert(key.to_owned(), value.clone());
            }
        }
    }
    if let Some(digest) = policy.get("profile_content_sha256") {
        source.insert("profile_content_sha256".to_owned(), digest.clone());
    }
    let owner = Value::Object(source);
    let candidate = policy.get("factory_candidate_fields");
    for (scope, fields) in [
        (
            "factory_format.fields",
            format.and_then(|format| format.get("fields")),
        ),
        ("factory_candidate_fields", candidate),
    ] {
        if let Some(fields) = fields.and_then(Value::as_object) {
            for (name, decision) in fields {
                push_assumption(
                    assumptions,
                    format!("{scope}.{name}"),
                    decision,
                    &owner,
                    target,
                );
            }
        }
    }
    let entries = policy
        .get("factory_logical_notches")
        .and_then(Value::as_object)
        .and_then(|record| record.get("entries"))
        .and_then(Value::as_list)
        .unwrap_or_default();
    for (index, entry) in entries.iter().enumerate() {
        let used = entry
            .as_object()
            .and_then(|entry| entry.get("fields"))
            .and_then(Value::as_object);
        if let Some(used) = used {
            for (role, field) in used {
                if let Some(decision) = field.as_object().and_then(|field| field.get("decision")) {
                    let path = format!("factory_logical_notches.entries[{index}].fields.{role}");
                    push_assumption(assumptions, path, decision, &owner, target);
                }
            }
        }
    }
}

fn push_assumption(
    assumptions: &mut Vec<Value>,
    field: String,
    decision: &Value,
    owner: &Value,
    target: Option<&Value>,
) {
    let state = decision
        .as_object()
        .and_then(|fields| fields.get("state"))
        .and_then(Value::as_text);
    if matches!(state, Some("assumed" | "unknown")) {
        let mut record = BTreeMap::from([
            ("field".to_owned(), Value::Text(field)),
            ("decision".to_owned(), decision.clone()),
            ("owner".to_owned(), owner.clone()),
        ]);
        if let Some(target) = target {
            record.insert("target".to_owned(), target.clone());
        }
        assumptions.push(Value::Object(record));
    }
}

fn fields(source: &BTreeMap<String, Value>, keys: &[&str]) -> BTreeMap<String, Value> {
    keys.iter()
        .filter_map(|&key| source.get(key).map(|value| (key.to_owned(), value.clone())))
        .collect()
}

fn open() -> Value {
    object([("state", text(State::Unknown.token()))])
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(key, val)| (key.to_owned(), val))
            .collect(),
    )
}
