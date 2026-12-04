//! Read-only quote pack content from the current drawing and its recipe.
use super::{declared_ease_scope, fields, object, open, piece_material_preview, text};
use crate::{design::Input, draft::Lengths, family::Size};
use sc_artifacts::Pattern;
use sc_profiles::State;
use sc_store::Value;
use std::collections::BTreeMap;

pub(crate) fn quote_inventory(
    drawing: &Pattern,
    materials: Option<&Value>,
    drafting: &str,
    measurements: Option<Value>,
) -> Value {
    let mut blocking_fields = Vec::new();
    let pieces: Vec<_> = drawing
        .pieces_in_name_order()
        .into_iter()
        .map(|piece| {
            let fabric = materials
                .and_then(|materials| piece_material_preview(materials, &piece.name))
                .unwrap_or_else(open);
            if fabric
                .as_object()
                .and_then(|fields| fields.get("state"))
                .and_then(Value::as_text)
                != Some(State::Known.token())
            {
                blocking_fields.push(Value::Text(format!(
                    "release_materials.assignments[{}]",
                    piece.name
                )));
            }
            if piece.quantity == 0 {
                blocking_fields.push(Value::Text(format!("pieces[{}].quantity", piece.name)));
            }
            object([
                ("name", text(&piece.name)),
                ("size", text(&piece.size)),
                ("cut_quantity", Value::Int(i64::from(piece.quantity))),
                ("fabric", fabric),
            ])
        })
        .collect();
    if pieces.is_empty() {
        blocking_fields.push(text("pieces"));
    }
    let state = if blocking_fields.is_empty() {
        State::Known
    } else {
        State::Unknown
    };
    if measurements.is_none() {
        blocking_fields.push(text("release_ease.mappings"));
    }
    object([
        (
            "design_revision",
            object([
                ("design", text(&drawing.design)),
                ("revision", text(&drawing.revision)),
                (
                    "draft_sha256",
                    Value::Text(sc_store::sha256_hex(drafting.as_bytes())),
                ),
            ]),
        ),
        ("style", text(&drawing.style)),
        ("inventory_state", text(state.token())),
        ("package_completeness", text("pending")),
        ("pieces", Value::List(pieces)),
        ("points_of_measure", measurements.unwrap_or_else(open)),
        ("blocking_fields", Value::List(blocking_fields)),
    ])
}

pub(crate) fn quote_pom_chart(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
    mut evaluated: impl FnMut(&Size) -> Result<(Vec<Input>, Lengths), String>,
) -> Result<Option<Value>, String> {
    if !description.contains_key("release_ease") {
        return Ok(None);
    }
    let sizes = if description.contains_key("sizes") {
        crate::family::sizes_of(description)?.list
    } else {
        vec![Size {
            name: description
                .get("size")
                .and_then(Value::as_text)
                .ok_or("the quote needs a named sample size")?
                .to_owned(),
            inputs: BTreeMap::new(),
        }]
    };
    let mut source = None;
    let mut rows = Vec::with_capacity(sizes.len());
    for size in &sizes {
        let at_size = |message: String| format!("size {}: {message}", size.name);
        let (inputs, lengths) = evaluated(size).map_err(at_size)?;
        let scope =
            declared_ease_scope(drawing, description, &inputs, || Ok(&lengths)).map_err(at_size)?;
        let scope = scope
            .as_ref()
            .and_then(Value::as_object)
            .ok_or("the quote needs a validated ease scope")?;
        let mappings = scope
            .get("mappings")
            .and_then(Value::as_list)
            .ok_or("the quote needs validated ease mappings")?;
        if mappings.is_empty() {
            return Ok(None);
        }
        let measurements = mappings
            .iter()
            .map(|mapping| {
                let record = mapping.as_object().ok_or("the quote needs a POM record")?;
                let name = record
                    .get("garment_pom")
                    .and_then(Value::as_text)
                    .ok_or("the quote needs a named garment POM")?;
                let um = record
                    .get("garment_pom_um")
                    .and_then(Value::as_int)
                    .ok_or("the quote needs a garment POM in whole micrometres")?;
                Ok((name.to_owned(), Value::Int(um)))
            })
            .collect::<Result<BTreeMap<_, _>, &str>>()?;
        rows.push(object([
            ("size", text(&size.name)),
            ("measurements_um", Value::Object(measurements)),
        ]));
        source.get_or_insert_with(|| Value::Object(fields(scope, &["id", "source", "revision"])));
    }
    Ok(source.map(|source| {
        object([
            ("state", text(State::Known.token())),
            ("method", text("recipe_regeneration")),
            ("source", source),
            ("sizes", Value::List(rows)),
        ])
    }))
}
