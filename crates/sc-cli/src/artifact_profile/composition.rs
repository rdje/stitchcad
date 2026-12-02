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

pub(crate) fn compose_named_format(
    profile: &mut Profile,
    declarations: &Value,
) -> Result<Option<Value>, Refusal> {
    let items = declarations
        .as_list()
        .ok_or_else(|| malformed("factory_profile.layers", "list the layer declarations"))?;
    let declarations = items
        .iter()
        .enumerate()
        .map(|(index, item)| read_declaration(profile, index, item))
        .collect::<Result<Vec<_>, _>>()?;
    let factory = format!("{}@{}", profile.profile_id, profile.content_version);
    let mut record = BTreeMap::new();
    for parameter in &mut profile.parameters {
        let mut contributions: Vec<_> = declarations
            .iter()
            .filter(|item| item.parameter.name == parameter.name)
            .map(|item| LayerDeclaration {
                layer: item.layer,
                source: &item.source,
                parameter: &item.parameter,
            })
            .collect();
        if contributions.is_empty() {
            continue;
        }
        contributions.push(LayerDeclaration {
            layer: Layer::FactoryOverride,
            source: &factory,
            parameter,
        });
        let result = compose_parameter(&contributions).map_err(|error| {
            let code = match error {
                CompositionError::Conflict { .. } => "profile_layer_conflict",
                CompositionError::Invalid { .. } => "profile_layer_invalid",
            };
            Refusal {
                code,
                field: format!("parameters[{}]", parameter.name),
                message: error.to_string(),
            }
        })?;
        let field = format!("parameters[{}]", parameter.name);
        let composed = result.ok_or_else(|| malformed(&field, "provide format declarations"))?;
        let effective = composed.effective_declaration().ok_or_else(|| Refusal {
            code: "profile_layer_no_selection",
            field: format!("parameters[{}]", parameter.name),
            message: "record a format value inside the permitted domain".to_owned(),
        })?;
        record.insert(parameter.name.clone(), composition_record(&composed));
        *parameter = effective;
    }
    Ok((!record.is_empty()).then_some(Value::Object(record)))
}

fn read_declaration(
    profile: &Profile,
    index: usize,
    value: &Value,
) -> Result<JobDeclaration, Refusal> {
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
    if !matches!(
        parameter.name.as_str(),
        "units" | "dxf_version_target" | "cut_sew_swap"
    ) {
        return Err(malformed(
            &format!("{path}.parameter.name"),
            "named draft composition accepts units, dxf_version_target and cut_sew_swap",
        ));
    }
    if !parameter.evidence.is_empty() {
        return Err(malformed(
            &format!("{path}.parameter.evidence"),
            "record claim evidence in the pinned profile",
        ));
    }
    if !profile
        .parameters
        .iter()
        .any(|field| field.name == parameter.name)
    {
        return Err(Refusal {
            code: "profile_field_missing",
            field: format!("parameters[{}]", parameter.name),
            message: "the pinned factory profile needs this declaration".to_owned(),
        });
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

pub(crate) fn record_named_composition(
    artifact: &mut DxfArtifact,
    composition: Value,
) -> Result<(), Refusal> {
    let Value::Object(mut record) = sc_store::parse(&artifact.record)
        .map_err(|error| malformed("record", &error.to_string()))?
    else {
        return Err(malformed("record", "the DXF record must be an object"));
    };
    record.insert("factory_composition".to_owned(), composition);
    artifact.record = Value::Object(record).to_text();
    Ok(())
}

fn malformed(field: &str, message: &str) -> Refusal {
    Refusal {
        code: "profile_layer_invalid",
        field: field.to_owned(),
        message: message.to_owned(),
    }
}
