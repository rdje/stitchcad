use super::shrinkage;
use sc_artifacts::DxfArtifact;
use sc_profiles::{
    compose_parameter, ComposedParameter, CompositionError, Layer, LayerDeclaration, ParamValue,
    Parameter, Profile, Refusal,
};
use sc_store::Value;
use std::collections::BTreeMap;

struct JobDeclaration {
    layer: Layer,
    source: String,
    parameter: Parameter,
}

impl JobDeclaration {
    fn layer(&self) -> LayerDeclaration<'_> {
        LayerDeclaration {
            layer: self.layer,
            source: &self.source,
            parameter: &self.parameter,
        }
    }
}

pub(super) const NOTCH_FIELD: &str = "notch_geometry";

#[derive(Default)]
pub(crate) struct DraftComposition {
    fields: BTreeMap<String, Value>,
    notches: BTreeMap<String, Vec<JobDeclaration>>,
}

impl DraftComposition {
    pub(super) fn compose_notch(
        &self,
        profile: &Profile,
        name: &str,
    ) -> Result<Option<(Parameter, Value)>, Refusal> {
        let Some(declarations) = self.notches.get(name) else {
            return Ok(None);
        };
        let layers = declarations
            .iter()
            .map(JobDeclaration::layer)
            .collect::<Vec<_>>();
        compose_field(profile, name, &layers).map(Some)
    }

    pub(super) fn notch_fields(&self) -> impl Iterator<Item = &str> {
        self.notches.keys().map(String::as_str)
    }

    pub(super) fn add_to(
        &self,
        artifact: &mut DxfArtifact,
        notches: BTreeMap<String, Value>,
    ) -> Result<(), Refusal> {
        if self.fields.is_empty() && notches.is_empty() {
            return Ok(());
        }
        let mut fields = self.fields.clone();
        fields.extend(notches);
        let Value::Object(mut record) = sc_store::parse(&artifact.record)
            .map_err(|error| malformed("record", &error.to_string()))?
        else {
            return Err(malformed("record", "the DXF record must be an object"));
        };
        record.insert("factory_composition".to_owned(), Value::Object(fields));
        artifact.record = Value::Object(record).to_text();
        Ok(())
    }
}

const NAMED_SCALARS: [&str; 6] = [
    "units",
    "dxf_version_target",
    "cut_sew_swap",
    "seam_allowance_policy",
    "max_cutting_width_mm",
    "min_knife_radius_mm",
];

pub(crate) fn compose_named_fields(
    profile: &mut Profile,
    declarations: &Value,
    has_pieces: bool,
) -> Result<DraftComposition, Refusal> {
    let items = declarations
        .as_list()
        .ok_or_else(|| malformed("factory_profile.layers", "list the layer declarations"))?;
    let declarations = items
        .iter()
        .enumerate()
        .map(|(index, item)| read_declaration(index, item))
        .collect::<Result<Vec<_>, _>>()?;
    let rule_fields = profile
        .artifact_rule_fields(sc_artifacts::TARGET)
        .map_err(|error| malformed("factory_profile.layers", &error.to_string()))?;
    let (notch_layers, declarations): (Vec<_>, Vec<_>) =
        declarations.into_iter().partition(|item| {
            let name = item.parameter.name.as_str();
            name == NOTCH_FIELD
                || (matches!(name, "sample_notch_geometry" | "notch_encoding")
                    && !rule_fields.contains(name))
        });
    let mut notches = BTreeMap::<_, Vec<_>>::new();
    for item in notch_layers {
        notches
            .entry(item.parameter.name.clone())
            .or_default()
            .push(item);
    }
    let mut inputs: BTreeMap<&str, Vec<LayerDeclaration<'_>>> = BTreeMap::new();
    for item in &declarations {
        let name = item.parameter.name.as_str();
        if NAMED_SCALARS.contains(&name)
            || rule_fields.contains(name)
            || (name == shrinkage::FIELD && has_pieces)
        {
            inputs.entry(name).or_default().push(item.layer());
        }
    }
    let mut record = BTreeMap::new();
    let mut updates = BTreeMap::new();
    for (name, contributions) in inputs {
        let (effective, decisions) = compose_field(profile, name, &contributions)?;
        record.insert(name.to_owned(), decisions);
        updates.insert(name, effective);
    }
    for parameter in &mut profile.parameters {
        if let Some(replacement) = updates.remove(parameter.name.as_str()) {
            *parameter = replacement;
        }
    }
    Ok(DraftComposition {
        fields: record,
        notches,
    })
}

fn compose_field(
    profile: &Profile,
    name: &str,
    contributions: &[LayerDeclaration<'_>],
) -> Result<(Parameter, Value), Refusal> {
    let field = format!("parameters[{name}]");
    let parameter = profile
        .parameters
        .iter()
        .find(|parameter| parameter.name == name)
        .ok_or_else(|| Refusal {
            code: "profile_field_missing",
            field: field.clone(),
            message: "the pinned factory profile needs this declaration".to_owned(),
        })?;
    let factory = format!("{}@{}", profile.profile_id, profile.content_version);
    let mut inputs = Vec::with_capacity(contributions.len() + 1);
    inputs.push(LayerDeclaration {
        layer: Layer::FactoryOverride,
        source: &factory,
        parameter,
    });
    inputs.extend_from_slice(contributions);
    let result = compose_parameter(&inputs).map_err(|error| {
        let code = match error {
            CompositionError::Conflict { .. } => "profile_layer_conflict",
            CompositionError::Invalid { .. } => "profile_layer_invalid",
        };
        Refusal {
            code,
            field: field.clone(),
            message: error.to_string(),
        }
    })?;
    let composed = result.ok_or_else(|| malformed(&field, "provide sourced declarations"))?;
    let effective = composed.effective_declaration().ok_or_else(|| Refusal {
        code: "profile_layer_no_selection",
        field,
        message: "record a value inside the permitted domain".to_owned(),
    })?;
    Ok((effective, composition_record(&composed)))
}

fn read_declaration(index: usize, value: &Value) -> Result<JobDeclaration, Refusal> {
    let path = format!("factory_profile.layers[{index}]");
    let fields = value
        .as_object()
        .ok_or_else(|| malformed(&path, "provide a layer, source and parameter"))?;
    if fields.len() != 3 {
        return Err(malformed(
            &path,
            "provide exactly a layer, source and parameter",
        ));
    }
    let read = |key| fields.get(key).and_then(Value::as_text);
    let layer = Layer::ORDER
        .into_iter()
        .find(|layer| Some(layer.token()) == read("layer") && *layer != Layer::FactoryOverride)
        .ok_or_else(|| {
            malformed(
                &format!("{path}.layer"),
                "use hard_restriction, preference or default. The pinned profile supplies the factory override",
            )
        })?;
    let source = read("source")
        .filter(|source| !source.trim().is_empty())
        .ok_or_else(|| malformed(&format!("{path}.source"), "name the source"))?;
    let parameter = fields.get("parameter").ok_or_else(|| {
        malformed(
            &format!("{path}.parameter"),
            "provide a typed parameter declaration",
        )
    })?;
    let parameter = Parameter::from_value(parameter).map_err(|errors| {
        malformed(
            &format!("{path}.parameter"),
            &errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;
    if !parameter.evidence.is_empty() {
        return Err(malformed(
            &format!("{path}.parameter.evidence"),
            "record claim evidence in the pinned profile",
        ));
    }
    Ok(JobDeclaration {
        layer,
        source: source.to_owned(),
        parameter,
    })
}

fn composition_record(composed: &ComposedParameter<'_>) -> Value {
    let sources = |items: &[LayerDeclaration<'_>]| {
        Value::List(items.iter().copied().map(source_record).collect())
    };
    let allowed = composed.allowed.as_ref().map_or(Value::Null, |values| {
        Value::List(values.iter().map(ParamValue::to_value).collect())
    });
    Value::Object(BTreeMap::from([
        (
            "selected".to_owned(),
            composed.selected.map_or(Value::Null, source_record),
        ),
        ("allowed".to_owned(), allowed),
        ("restrictions".to_owned(), sources(&composed.restrictions)),
        ("overridden".to_owned(), sources(&composed.overridden)),
        ("excluded".to_owned(), sources(&composed.excluded)),
    ]))
}

fn source_record(input: LayerDeclaration<'_>) -> Value {
    let mut fields = BTreeMap::from([
        (
            "layer".to_owned(),
            Value::Text(input.layer.token().to_owned()),
        ),
        ("source".to_owned(), Value::Text(input.source.to_owned())),
        (
            "state".to_owned(),
            Value::Text(input.parameter.state.token().to_owned()),
        ),
    ]);
    if let Some(value) = &input.parameter.value {
        fields.insert("value".to_owned(), value.to_value());
    }
    Value::Object(fields)
}

fn malformed(field: &str, message: &str) -> Refusal {
    Refusal {
        code: "profile_layer_invalid",
        field: field.to_owned(),
        message: message.to_owned(),
    }
}
