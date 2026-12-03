//! A read-only release manifest preview built from actual production writer results.
use sc_artifacts::Pattern;
use sc_core::command::ArtifactDisposition;
use sc_profiles::State;
use sc_store::Value;
use std::collections::BTreeMap;

pub(super) struct ProductionCheck {
    pub(super) policy: BTreeMap<String, Value>,
    pub(super) files: BTreeMap<String, Value>,
}

impl ProductionCheck {
    pub(super) fn into_report(mut self) -> Value {
        self.policy
            .insert("artifact_hashes".to_owned(), Value::Object(self.files));
        Value::Object(self.policy)
    }

    pub(super) fn manifest_preview(
        self,
        drawing: &Pattern,
        measurements: Value,
        recipe: &str,
        drafting: &str,
    ) -> Value {
        let open_sources = [
            "inputs.materials",
            "sizes_and_pieces.size_set",
            "sizes_and_pieces.cut_plan",
            "sizes_and_pieces.sewing_accounts",
            "sizes_and_pieces.notions",
        ];
        let mut assumptions: Vec<_> = open_sources
            .into_iter()
            .map(|field| {
                object([
                    ("field", text(field)),
                    ("state", text(State::Unknown.token())),
                    ("disposition", text(ArtifactDisposition::Block.token())),
                ])
            })
            .collect();
        collect_profile_assumptions(&self.policy, &mut assumptions);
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
        let profile = fields(
            &self.policy,
            &[
                "factory_format",
                "factory_candidate_fields",
                "factory_composition",
                "factory_logical_notches",
                "profile_content_sha256",
            ],
        );
        let config = self
            .policy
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
            .collect();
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
                    ("ease_set", open()),
                    ("materials", open()),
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
            ("resolved_profile_versions", Value::List(vec![profile])),
            (
                "sizes_and_pieces",
                object([
                    ("size_set", open()),
                    ("pieces", pieces),
                    ("cut_plan", open()),
                    ("sewing_accounts", open()),
                    ("notions", open()),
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
                    ("exporter", Value::Object(config)),
                ]),
            ),
            ("artifact_hashes", Value::Object(self.files)),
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
}

fn collect_profile_assumptions(policy: &BTreeMap<String, Value>, assumptions: &mut Vec<Value>) {
    let format = policy
        .get("factory_format")
        .and_then(Value::as_object)
        .and_then(|format| format.get("fields"));
    let candidate = policy.get("factory_candidate_fields");
    for (scope, fields) in [
        ("factory_format.fields", format),
        ("factory_candidate_fields", candidate),
    ] {
        if let Some(fields) = fields.and_then(Value::as_object) {
            for (name, decision) in fields {
                push_assumption(assumptions, format!("{scope}.{name}"), decision);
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
                    push_assumption(assumptions, path, decision);
                }
            }
        }
    }
}

fn push_assumption(assumptions: &mut Vec<Value>, field: String, decision: &Value) {
    let state = decision
        .as_object()
        .and_then(|fields| fields.get("state"))
        .and_then(Value::as_text);
    if matches!(state, Some("assumed" | "unknown")) {
        assumptions.push(object([
            ("field", Value::Text(field)),
            ("decision", decision.clone()),
        ]));
    }
}

fn fields(source: &BTreeMap<String, Value>, keys: &[&str]) -> Value {
    Value::Object(
        keys.iter()
            .filter_map(|&key| source.get(key).map(|value| (key.to_owned(), value.clone())))
            .collect(),
    )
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
