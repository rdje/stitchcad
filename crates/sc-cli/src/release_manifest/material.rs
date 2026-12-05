//! Material references carried by one native drawing description.
use super::{object, text, DeclarationScope};
use sc_artifacts::Pattern;
use sc_core::ontology::{EntityId, MaterialAssignment};
use sc_profiles::State;
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Presents a piece assignment from a checked material scope.
/// Resolved assignments include the material name, source and exact decimal revision.
/// Open assignments preserve any authored reason. An absent scope has no preview.
#[must_use]
pub fn piece_material_preview(scope: &Value, piece: &str) -> Option<Value> {
    let fields = scope.as_object()?;
    let assignment = fields.get("assignments")?.as_object()?.get(piece)?;
    let Some(id) = assignment
        .as_object()?
        .get("material_id")
        .and_then(Value::as_text)
    else {
        return Some(assignment.clone());
    };
    let material = fields
        .get("declarations")?
        .as_object()?
        .get(id)?
        .as_object()?;
    let revision = material.get("revision")?.as_int()?.to_string();
    Some(object([
        ("state", text(State::Known.token())),
        ("name", material.get("name")?.clone()),
        ("source", material.get("source")?.clone()),
        ("revision", Value::Text(revision)),
    ]))
}

pub(crate) fn declared_material_scope(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
) -> Result<Option<DeclarationScope>, String> {
    let Some(MaterialSources {
        declarations,
        assignments,
    }) = material_sources(description)?
    else {
        return Ok(None);
    };
    let declarations: BTreeMap<_, _> = declarations.into_iter().map(|row| (row.id, row)).collect();

    let pieces: BTreeSet<_> = drawing.pieces.iter().map(|piece| &piece.name).collect();
    if let Some(piece) = assignments.keys().find(|piece| !pieces.contains(piece)) {
        return Err(format!(
            "release_materials.assignments names no drawn piece {piece}"
        ));
    }
    let mut used = BTreeSet::new();
    let mut assigned = BTreeMap::new();
    let mut unresolved_pieces = Vec::new();
    for piece in pieces {
        let assignment = assignments
            .get(piece)
            .map(read_material_assignment)
            .transpose()
            .map_err(|error| format!("release_materials.assignments[{piece}]: {error}"))?;
        let record = match assignment {
            Some(MaterialAssignment::Assigned(id)) => {
                if !declarations.contains_key(&id) {
                    return Err(format!(
                        "release_materials.assignments[{piece}] names an undeclared material"
                    ));
                }
                used.insert(id);
                object([
                    ("state", text(State::Known.token())),
                    ("material_id", Value::Text(id.to_string())),
                ])
            }
            unresolved => {
                unresolved_pieces.push(piece.clone());
                let mut fields =
                    BTreeMap::from([("state".to_owned(), text(State::Unknown.token()))]);
                if let Some(MaterialAssignment::Unresolved(reason)) = unresolved {
                    fields.insert("reason".to_owned(), Value::Text(reason));
                }
                Value::Object(fields)
            }
        };
        assigned.insert(piece.clone(), record);
    }
    let used = declarations
        .into_iter()
        .filter(|(id, _)| used.contains(id))
        .map(|(id, declaration)| (id.to_string(), Value::Object(declaration.record_fields())))
        .collect();
    let state = if unresolved_pieces.is_empty() {
        State::Known
    } else {
        State::Unknown
    };
    Ok(Some(DeclarationScope {
        record: object([
            ("state", text(state.token())),
            ("design_revision", text(&drawing.revision)),
            ("declarations", Value::Object(used)),
            ("assignments", Value::Object(assigned)),
        ]),
        unresolved: unresolved_pieces,
    }))
}

pub(crate) struct MaterialSources<'a> {
    pub(crate) declarations: Vec<MaterialSource<'a>>,
    assignments: &'a BTreeMap<String, Value>,
}

pub(crate) struct MaterialSource<'a> {
    pub(crate) id: EntityId,
    pub(crate) source: EntityId,
    revision: i64,
    pub(crate) name: &'a str,
}

impl MaterialSource<'_> {
    pub(crate) fn record_fields(&self) -> BTreeMap<String, Value> {
        BTreeMap::from([
            ("source".to_owned(), Value::Text(self.source.to_string())),
            ("revision".to_owned(), Value::Int(self.revision)),
            ("name".to_owned(), text(self.name)),
        ])
    }
}

pub(crate) fn material_sources(
    description: &BTreeMap<String, Value>,
) -> Result<Option<MaterialSources<'_>>, String> {
    let Some(scope) = description.get("release_materials") else {
        return Ok(None);
    };
    let scope = scope
        .as_object()
        .ok_or("release_materials must be an object")?;
    let declared = scope
        .get("declarations")
        .and_then(Value::as_list)
        .ok_or("release_materials.declarations must list the materials")?;
    let assignments = scope
        .get("assignments")
        .and_then(Value::as_object)
        .ok_or("release_materials.assignments must name the pieces")?;
    if scope.len() != 2 {
        return Err("release_materials has declarations and assignments".to_owned());
    }
    let mut seen = BTreeSet::new();
    let declarations = declared
        .iter()
        .enumerate()
        .map(|(index, declaration)| {
            let material = read_material(declaration)
                .map_err(|error| format!("release_materials.declarations[{index}]: {error}"))?;
            if !seen.insert(material.id) {
                return Err(format!(
                    "material {} is declared more than once",
                    material.id
                ));
            }
            Ok(material)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(MaterialSources {
        declarations,
        assignments,
    }))
}

fn read_material(value: &Value) -> Result<MaterialSource<'_>, &'static str> {
    let fields = value
        .as_object()
        .ok_or("a material declaration must be an object")?;
    let id = entity(fields.get("id")).ok_or("give the material id as a ULID")?;
    let source = entity(fields.get("source")).ok_or("give the source id as a ULID")?;
    let revision = fields
        .get("revision")
        .and_then(Value::as_int)
        .filter(|revision| *revision >= 0)
        .ok_or("give the material revision as a nonnegative integer")?;
    let name = fields
        .get("name")
        .and_then(Value::as_text)
        .filter(|name| !name.trim().is_empty())
        .ok_or("give the material a name")?;
    if fields.len() != 4 {
        return Err("a material declaration has id, source, revision and name");
    }
    Ok(MaterialSource {
        id,
        source,
        revision,
        name,
    })
}

pub(crate) fn read_material_assignment(value: &Value) -> Result<MaterialAssignment, &'static str> {
    let fields = value.as_object().ok_or("an assignment must be an object")?;
    if fields.len() == 1 {
        if let Some(id) = entity(fields.get("material_id")) {
            return Ok(MaterialAssignment::Assigned(id));
        }
        if let Some(reason) = fields
            .get("unresolved")
            .and_then(Value::as_text)
            .filter(|reason| !reason.trim().is_empty())
        {
            return Ok(MaterialAssignment::Unresolved(reason.to_owned()));
        }
    }
    Err("give a material_id ULID or a nonblank unresolved reason")
}

fn entity(value: Option<&Value>) -> Option<EntityId> {
    value.and_then(Value::as_text)?.parse().ok()
}
