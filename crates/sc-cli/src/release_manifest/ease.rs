//! Revisioned body-to-garment ease mappings checked against the current recipe.
use super::{object, text};
use crate::{design::Input, draft::Lengths};
use sc_artifacts::Pattern;
use sc_core::ontology::EntityId;
use sc_profiles::State;
use sc_store::Value;
use sc_units::Length;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn declared_ease_scope<'lengths>(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
    measurements: &[Input],
    evaluated_lengths: impl FnOnce() -> Result<&'lengths Lengths, String>,
) -> Result<Option<Value>, String> {
    let Some(value) = description.get("release_ease") else {
        return Ok(None);
    };
    let fields = value.as_object().ok_or("release_ease must be an object")?;
    let id = entity(fields.get("id"), "ease set id")?;
    let source = entity(fields.get("source"), "ease source id")?;
    let revision = fields
        .get("revision")
        .and_then(Value::as_int)
        .filter(|revision| *revision >= 0)
        .ok_or("give the ease revision as a nonnegative integer")?;
    let mappings = fields
        .get("mappings")
        .and_then(Value::as_list)
        .ok_or("release_ease.mappings must list body-to-garment mappings")?;
    if fields.len() != 4 {
        return Err("release_ease has id, source, revision and mappings".to_owned());
    }
    let lengths = evaluated_lengths()?;
    let mut garment_poms = BTreeSet::new();
    let mut records = Vec::with_capacity(mappings.len());
    for (index, mapping) in mappings.iter().enumerate() {
        let (pom, record) = read_mapping(mapping, measurements, lengths)
            .map_err(|error| format!("release_ease.mappings[{index}]: {error}"))?;
        if !garment_poms.insert(pom) {
            return Err(format!(
                "more than one ease mapping produces garment POM {pom}"
            ));
        }
        records.push(record);
    }
    Ok(Some(object([
        ("state", text(State::Known.token())),
        ("id", Value::Text(id.to_string())),
        ("source", Value::Text(source.to_string())),
        ("revision", Value::Int(revision)),
        ("design_revision", text(&drawing.revision)),
        ("mappings", Value::List(records)),
    ])))
}

fn read_mapping<'a>(
    value: &'a Value,
    measurements: &[Input],
    lengths: &Lengths,
) -> Result<(&'a str, Value), String> {
    let fields = value
        .as_object()
        .ok_or("an ease mapping must be an object")?;
    let read = |key| {
        fields
            .get(key)
            .and_then(Value::as_text)
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| format!("give {key} as text"))
    };
    let body = read("body")?;
    let pom = read("garment_pom")?;
    let amount = read("ease")?;
    let fit = read("fit")?;
    if !matches!(fit, "close" | "semi" | "loose") {
        return Err("fit must be close, semi or loose".to_owned());
    }
    let compression = fields
        .get("compression_provenance")
        .map(|value| entity(Some(value), "compression provenance id"))
        .transpose()?;
    let measurement = fields
        .get("measurement")
        .map(read_measurement)
        .transpose()?;
    if fields.len() != 4 + usize::from(compression.is_some()) + usize::from(measurement.is_some()) {
        return Err("an ease mapping has body, garment_pom, ease, fit and optional compression_provenance and measurement".to_owned());
    }
    let body_um = measurements
        .iter()
        .find(|input| input.token == body)
        .ok_or_else(|| format!("no body measurement input is named {body}"))?
        .value
        .as_micrometres();
    if measurements.iter().any(|input| input.token == pom) || amount == body || amount == pom {
        return Err(
            "the garment POM must be a recipe length, and the ease must have its own name"
                .to_owned(),
        );
    }
    let evaluated = |name| {
        lengths
            .get(name)
            .copied()
            .ok_or_else(|| format!("no length is named {name}"))
    };
    let pom_um = evaluated(pom)?;
    let ease_um = evaluated(amount)?;
    if ease_um < 0 && compression.is_none() {
        return Err("negative ease needs explicit compression provenance".to_owned());
    }
    if body_um <= 0
        || pom_um <= 0
        || i128::from(body_um) + i128::from(ease_um) != i128::from(pom_um)
    {
        return Err(format!(
            "positive {body} plus {amount} must equal positive {pom} exactly"
        ));
    }
    let mut record = BTreeMap::from([
        ("body".to_owned(), text(body)),
        ("body_um".to_owned(), Value::Int(body_um)),
        ("garment_pom".to_owned(), text(pom)),
        ("garment_pom_um".to_owned(), Value::Int(pom_um)),
        ("ease".to_owned(), text(amount)),
        ("ease_um".to_owned(), Value::Int(ease_um)),
        ("fit".to_owned(), text(fit)),
    ]);
    if let Some(provenance) = compression {
        record.insert(
            "compression_provenance".to_owned(),
            Value::Text(provenance.to_string()),
        );
    }
    if let Some(measurement) = measurement {
        record.insert("measurement".to_owned(), measurement.clone());
    }
    Ok((pom, Value::Object(record)))
}

fn read_measurement(value: &Value) -> Result<&Value, &'static str> {
    let fields = value.as_object().ok_or("measurement must be an object")?;
    let landmarks = fields
        .get("landmarks")
        .and_then(Value::as_list)
        .ok_or("measurement.landmarks must name two garment landmarks")?;
    let nonblank = |value: &Value| value.as_text().is_some_and(|text| !text.trim().is_empty());
    if landmarks.len() != 2 || !landmarks.iter().all(nonblank) {
        return Err("measurement.landmarks must name two garment landmarks");
    }
    if !fields.get("procedure").is_some_and(nonblank) {
        return Err("measurement.procedure must describe how to measure the garment");
    }
    let tolerance = fields
        .get("tolerance_um")
        .and_then(Value::as_int)
        .filter(|&value| value >= 0 && Length::from_micrometres(value).is_ok());
    if tolerance.is_none() {
        return Err("measurement.tolerance_um must be a nonnegative length in whole micrometres");
    }
    if fields.len() != 3 {
        return Err("measurement has landmarks, procedure and tolerance_um");
    }
    Ok(value)
}

fn entity(value: Option<&Value>, role: &str) -> Result<EntityId, String> {
    value
        .and_then(Value::as_text)
        .and_then(|token| token.parse().ok())
        .ok_or_else(|| format!("give the {role} as a ULID"))
}
