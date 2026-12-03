use super::{format_record, DxfFieldDecision};
use sc_artifacts::{MarkKind, NotchGeometry, Pattern};
use sc_core::command::ArtifactDisposition;
use sc_core::ontology::NotchProfileBindings;
use sc_profiles::{NotchArtifactScope, NotchContext, ParamValue, Refusal};
use sc_store::Value;
use std::collections::BTreeMap;

pub(super) struct LogicalNotches {
    pub(super) geometry: BTreeMap<NotchProfileBindings, NotchGeometry>,
    pub(super) record: Value,
    pub(super) assumed: bool,
    pub(super) preferred: bool,
}

impl LogicalNotches {
    pub(super) fn draws(&self, bindings: NotchProfileBindings) -> bool {
        self.geometry
            .get(&bindings)
            .is_some_and(|&geometry| geometry != NotchGeometry::Open)
    }

    pub(super) fn has_omissions(&self) -> bool {
        self.geometry
            .values()
            .any(|&value| value == NotchGeometry::Open)
    }
}

pub(super) fn requested_notch_context(value: Option<&Value>) -> Option<NotchContext> {
    match value.and_then(Value::as_text)? {
        "sample" => Some(NotchContext::Sample),
        "production" => Some(NotchContext::Production),
        _ => None,
    }
}

pub(super) fn prepare_logical_notches<'a>(
    drawing: &Pattern,
    context: Option<NotchContext>,
    scope_of: impl Fn(NotchProfileBindings, NotchContext) -> Result<NotchArtifactScope<'a>, Refusal>,
) -> Result<Option<LogicalNotches>, Refusal> {
    let mut groups = BTreeMap::<_, BTreeMap<_, usize>>::new();
    for piece in &drawing.pieces {
        for mark in &piece.marks {
            if let MarkKind::ProfileNotch(bindings) = mark.kind {
                *groups
                    .entry(bindings)
                    .or_default()
                    .entry((&piece.name, &piece.size))
                    .or_default() += 1;
            }
        }
    }
    if groups.is_empty() {
        return Ok(None);
    }
    let context = context.ok_or_else(|| Refusal {
        code: "profile_notch_context_required",
        field: "factory_profile.notch_context".to_owned(),
        message: "choose sample or production dimensions for the bound cut notches".to_owned(),
    })?;
    let token = match context {
        NotchContext::Sample => "sample",
        NotchContext::Production => "production",
    };

    let mut geometry = BTreeMap::new();
    let mut entries = Vec::with_capacity(groups.len());
    let mut assumed = false;
    let mut preferred = false;
    for (bindings, pieces) in groups {
        let scope = scope_of(bindings, context)?;
        let settings = scope.drawn_notch_geometry()?;
        let open = settings == NotchGeometry::Open;
        assumed |= !open && scope.policy.disposition() == ArtifactDisposition::Badge;
        preferred |= !open && scope.policy.preference_badge();
        geometry.insert(bindings, settings);
        let fields = scope
            .fields
            .iter()
            .map(|field| {
                let decision = DxfFieldDecision {
                    parameter: field.parameter,
                    policy: field.policy,
                    resolution: None,
                };
                let value = field
                    .parameter
                    .value
                    .as_ref()
                    .map_or(Value::Null, ParamValue::to_value);
                let mut record = BTreeMap::from([
                    (
                        "field".to_owned(),
                        Value::Text(field.parameter.name.clone()),
                    ),
                    ("decision".to_owned(), format_record(&decision, value)),
                ]);
                if let Some(resolve) = field.parameter.resolve {
                    record.insert(
                        "resolve".to_owned(),
                        Value::Text(resolve.token().to_owned()),
                    );
                }
                (field.role.to_owned(), Value::Object(record))
            })
            .collect();
        let affected = pieces
            .into_iter()
            .map(|((piece, size), count)| {
                Value::Object(BTreeMap::from([
                    ("piece".to_owned(), Value::Text(piece.clone())),
                    ("size".to_owned(), Value::Text(size.clone())),
                    (
                        "marks".to_owned(),
                        Value::Int(i64::try_from(count).unwrap_or(i64::MAX)),
                    ),
                ]))
            })
            .collect();
        entries.push(Value::Object(BTreeMap::from([
            ("drawn".to_owned(), Value::Bool(!open)),
            ("affected_pieces".to_owned(), Value::List(affected)),
            ("fields".to_owned(), Value::Object(fields)),
        ])));
    }
    Ok(Some(LogicalNotches {
        geometry,
        record: Value::Object(BTreeMap::from([
            ("context".to_owned(), Value::Text(token.to_owned())),
            ("entries".to_owned(), Value::List(entries)),
        ])),
        assumed,
        preferred,
    }))
}
