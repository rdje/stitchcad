//! Material references and outstanding property observations for the draft.
use super::{piece_identity::canonical_id, Fields};
use crate::release_manifest::material_sources;
use sc_core::{
    design::DesignGarment,
    ontology::{
        EntityId, Material, MaterialDefinition, MaterialInventory, MaterialProperty,
        MaterialPropertyDeclaration,
    },
    value::{
        CanonicalInputTarget, CanonicalInputs, LengthDeclaration, LengthDeclarationDefinition,
        LengthState, ScalarInputDeclaration, ScalarInputDeclarationDefinition, ScalarInputKind,
        ScalarInputState,
    },
};
use sc_measure::DesignSources;
use sc_profiles::State;
use sc_store::Value;
use std::collections::BTreeMap;

pub(super) const MATERIAL_BINDINGS: &str = "material_property_bindings";
const PROPERTIES: [(&str, MaterialProperty); 5] = [
    ("width", MaterialProperty::Width),
    ("nap", MaterialProperty::Nap),
    ("directional_print", MaterialProperty::DirectionalPrint),
    ("striped", MaterialProperty::Striped),
    ("checked", MaterialProperty::Checked),
];

#[derive(Clone, Copy)]
struct PropertyBinding {
    id: EntityId,
    observation: EntityId,
}

type Bindings = BTreeMap<EntityId, [PropertyBinding; 5]>;

fn saved_bindings(description: &Fields) -> Result<Bindings, String> {
    let Some(value) = description.get(MATERIAL_BINDINGS) else {
        return Ok(BTreeMap::new());
    };
    value
        .as_object()
        .ok_or("material property bindings must be an object")?
        .iter()
        .map(|(material, properties)| {
            let id: EntityId = material
                .parse()
                .map_err(|_| "invalid bound material identity")?;
            if id.to_string() != *material {
                return Err("material bindings need a canonical material identity".to_owned());
            }
            let properties = properties
                .as_object()
                .ok_or("material properties must be an object")?;
            if properties.len() != PROPERTIES.len() {
                return Err(format!("material {material} needs five property bindings"));
            }
            let bindings = PROPERTIES.map(|(key, _)| {
                let record = properties
                    .get(key)
                    .and_then(Value::as_object)
                    .ok_or_else(|| format!("material {material} has no {key} binding"))?;
                let read = |field| {
                    record
                        .get(field)
                        .and_then(canonical_id)
                        .ok_or_else(|| format!("material {material} has invalid {key} {field}"))
                };
                Ok::<_, String>(PropertyBinding {
                    id: read("id")?,
                    observation: read("observation")?,
                })
            });
            let [width, nap, directional_print, striped, checked] = bindings;
            Ok((id, [width?, nap?, directional_print?, striped?, checked?]))
        })
        .collect()
}

pub(super) fn validated_ids(description: &Fields) -> Result<Vec<EntityId>, String> {
    if !description.contains_key(MATERIAL_BINDINGS) {
        return Ok(Vec::new());
    }
    let bindings = saved_bindings(description)?;
    let source =
        material_sources(description)?.ok_or("material bindings need material declarations")?;
    if source.declarations.len() != bindings.len()
        || source
            .declarations
            .iter()
            .any(|row| !bindings.contains_key(&row.id))
    {
        return Err("material property bindings do not match the declared materials".to_owned());
    }
    Ok(bindings
        .into_values()
        .flatten()
        .flat_map(|binding| [binding.id, binding.observation])
        .collect())
}

pub(super) fn bind_properties(
    description: &mut Fields,
    previous: Option<&Fields>,
    fresh: &mut impl FnMut() -> Result<EntityId, String>,
) -> Result<(), String> {
    // Let the draft's release validation issue its existing diagnostic for bad declarations.
    let Ok(Some(source)) = material_sources(description) else {
        return Ok(());
    };
    let prior = previous
        .map(saved_bindings)
        .transpose()?
        .unwrap_or_default();
    let mut bindings = BTreeMap::new();
    for row in source.declarations {
        let retained = prior.get(&row.id);
        let properties = PROPERTIES
            .into_iter()
            .enumerate()
            .map(|(index, (key, _))| {
                let binding = match retained.and_then(|bindings| bindings.get(index)) {
                    Some(binding) => *binding,
                    None => PropertyBinding {
                        id: fresh()?,
                        observation: fresh()?,
                    },
                };
                Ok((
                    key.to_owned(),
                    Value::Object(BTreeMap::from([
                        ("id".to_owned(), Value::Text(binding.id.to_string())),
                        (
                            "observation".to_owned(),
                            Value::Text(binding.observation.to_string()),
                        ),
                    ])),
                ))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        bindings.insert(row.id.to_string(), Value::Object(properties));
    }
    if !bindings.is_empty() {
        description.insert(MATERIAL_BINDINGS.to_owned(), Value::Object(bindings));
    }
    Ok(())
}

pub(super) struct DraftCatalog {
    pub(super) inputs: CanonicalInputs,
    pub(super) materials: MaterialInventory,
    pub(super) draft_count: usize,
}

fn before_draft<T>(items: &[T], draft_count: usize) -> Result<&[T], String> {
    items
        .len()
        .checked_sub(draft_count)
        .and_then(|end| items.get(..end))
        .ok_or_else(|| "invalid existing draft material scope".to_owned())
}

pub(super) fn build(
    description: &Fields,
    base: &DesignGarment<DesignSources>,
    canonical: &CanonicalInputs,
) -> Result<DraftCatalog, String> {
    let sources = material_sources(description)?;
    let bindings = saved_bindings(description)?;
    let prior_count = base.draft_material_count();
    let flag_count = prior_count
        .checked_mul(PROPERTIES.len() - 1)
        .ok_or("invalid existing draft flag scope")?;
    let mut lengths = before_draft(canonical.lengths(), prior_count)?.to_vec();
    let mut scalars = before_draft(canonical.scalars(), flag_count)?.to_vec();
    let mut materials = before_draft(base.inputs().materials().materials(), prior_count)?.to_vec();
    let mut definitions = Vec::new();
    for row in sources.into_iter().flat_map(|scope| scope.declarations) {
        let &[width, nap, directional_print, striped, checked] = bindings
            .get(&row.id)
            .ok_or_else(|| format!("{} has no saved material property bindings", row.name))?;
        lengths.push(
            LengthDeclaration::new(LengthDeclarationDefinition {
                id: width.id,
                source: row.source,
                state: LengthState::Unknown {
                    observation: width.observation,
                },
            })
            .map_err(|error| error.to_string())?,
        );
        for binding in [nap, directional_print, striped, checked] {
            scalars.push(
                ScalarInputDeclaration::new(ScalarInputDeclarationDefinition {
                    id: binding.id,
                    source: row.source,
                    kind: ScalarInputKind::Boolean,
                    state: ScalarInputState::Unknown {
                        observation: binding.observation,
                    },
                })
                .map_err(|error| error.to_string())?,
            );
        }
        let boolean = |binding: PropertyBinding| CanonicalInputTarget::Scalar {
            declaration: binding.id,
            kind: ScalarInputKind::Boolean,
        };
        definitions.push(MaterialDefinition {
            id: row.id,
            source: row.source,
            name: row.name.to_owned(),
            composition: None,
            width: CanonicalInputTarget::Length(width.id),
            nap: boolean(nap),
            directional_print: boolean(directional_print),
            striped: boolean(striped),
            checked: boolean(checked),
            shrinkage: None,
        });
    }
    let inputs = CanonicalInputs::with_logicals(lengths, scalars, canonical.logicals().clone())
        .map_err(|error| error.to_string())?;
    let draft_count = definitions.len();
    for definition in definitions {
        materials.push(Material::new(definition, &inputs).map_err(|error| error.to_string())?);
    }
    let materials =
        MaterialInventory::new(materials, &inputs).map_err(|error| error.to_string())?;
    Ok(DraftCatalog {
        inputs,
        materials,
        draft_count,
    })
}

fn material_records(
    description: &Fields,
    inputs: &CanonicalInputs,
    inventory: &MaterialInventory,
) -> Result<Vec<Value>, String> {
    material_sources(description)?
        .into_iter()
        .flat_map(|scope| scope.declarations)
        .map(|row| {
            let material = inventory.material(row.id).ok_or("no validated material")?;
            let properties = PROPERTIES
                .into_iter()
                .map(|(key, property)| {
                    let declaration = material
                        .property_declaration(property, inputs)
                        .map_err(|error| error.to_string())?;
                    let (id, observation) = match declaration {
                        MaterialPropertyDeclaration::Length(value) => {
                            let LengthState::Unknown { observation } = value.state() else {
                                return Err("expected an open material width".to_owned());
                            };
                            (value.id(), observation)
                        }
                        MaterialPropertyDeclaration::Scalar(value) => {
                            let ScalarInputState::Unknown { observation } = value.state() else {
                                return Err("expected an open material property".to_owned());
                            };
                            (value.id(), observation)
                        }
                    };
                    Ok((
                        key.to_owned(),
                        Value::Object(BTreeMap::from([
                            ("id".to_owned(), Value::Text(id.to_string())),
                            (
                                "state".to_owned(),
                                Value::Text(State::Unknown.token().to_owned()),
                            ),
                            (
                                "observation".to_owned(),
                                Value::Text(observation.to_string()),
                            ),
                        ])),
                    ))
                })
                .collect::<Result<BTreeMap<_, _>, String>>()?;
            let mut fields = row.record_fields();
            fields.insert("id".to_owned(), Value::Text(material.id().to_string()));
            fields.insert("properties".to_owned(), Value::Object(properties));
            Ok(Value::Object(fields))
        })
        .collect()
}

pub(super) fn record(description: &Fields, catalog: &Result<DraftCatalog, String>) -> Value {
    let records = catalog
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|catalog| material_records(description, &catalog.inputs, &catalog.materials));
    let fields = match records {
        Ok(materials) => BTreeMap::from([
            (
                "state".to_owned(),
                Value::Text(State::Known.token().to_owned()),
            ),
            ("materials".to_owned(), Value::List(materials)),
        ]),
        Err(reason) => BTreeMap::from([
            (
                "state".to_owned(),
                Value::Text(State::Unknown.token().to_owned()),
            ),
            ("reason".to_owned(), Value::Text(reason)),
        ]),
    };
    Value::Object(fields)
}
