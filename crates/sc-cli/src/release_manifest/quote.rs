//! Read-only quote pack content from the current drawing and its recipe.
use super::{
    declared_ease_scope, fields, object, open, piece_material_preview, text, DeclarationScope,
};
use crate::{design::Input, draft::Lengths, family::Size};
use sc_artifacts::Pattern;
use sc_profiles::{date_is_valid, State};
use sc_store::Value;
use std::collections::BTreeMap;

pub(crate) struct QuoteScope {
    pub(crate) materials: Option<DeclarationScope>,
    pub(crate) measurements: Option<DeclarationScope>,
    pub(crate) sewing: DeclarationScope,
    pub(crate) seam_allowances: Value,
    pub(crate) notions: Option<DeclarationScope>,
    pub(crate) issue: Option<Value>,
    pub(crate) order_quantities: Option<Value>,
}

pub(crate) fn quote_issue(description: &BTreeMap<String, Value>) -> Result<Option<Value>, String> {
    let Some(value) = description.get("quote_issue") else {
        return Ok(None);
    };
    let fields = value.as_object().ok_or("quote_issue must be an object")?;
    for field in ["style_id", "version"] {
        if !fields
            .get(field)
            .and_then(Value::as_text)
            .is_some_and(|text| !text.trim().is_empty())
        {
            return Err(format!("quote_issue.{field} must be nonblank text"));
        }
    }
    if !fields
        .get("issue_date")
        .and_then(Value::as_text)
        .is_some_and(date_is_valid)
    {
        return Err("quote_issue.issue_date must be a calendar date written YYYY-MM-DD".to_owned());
    }
    if fields.len() != 3 {
        return Err("quote_issue has style_id, version and issue_date".to_owned());
    }
    Ok(Some(value.clone()))
}

pub(crate) fn quote_order_quantities(
    counts: &Value,
    description: &BTreeMap<String, Value>,
) -> Result<Value, String> {
    let counts = counts
        .as_object()
        .ok_or("order_quantities must be an object")?;
    if counts.is_empty() {
        return Err("order_quantities must name at least one size".to_owned());
    }
    let mut remaining: BTreeMap<_, _> = counts
        .iter()
        .map(|(size, count)| (size.as_str(), count))
        .collect();
    let mut by_size = Vec::with_capacity(counts.len());
    let mut total = 0_i64;
    for size in quote_sizes(description)? {
        let Some(count) = remaining.remove(size.name.as_str()) else {
            continue;
        };
        if size.name.trim().is_empty() {
            return Err("order_quantities requires nonblank size names".to_owned());
        }
        let quantity = count
            .as_int()
            .filter(|quantity| *quantity > 0)
            .ok_or_else(|| {
                format!(
                    "order_quantities for {} must be a positive whole number",
                    size.name
                )
            })?;
        total = total
            .checked_add(quantity)
            .ok_or("order_quantities total exceeds the integer range")?;
        by_size.push(object([
            ("size", text(&size.name)),
            ("quantity", Value::Int(quantity)),
        ]));
    }
    if let Some((size, _)) = remaining.first_key_value() {
        return Err(format!("order_quantities names an undeclared size {size}"));
    }
    Ok(object([
        ("by_size", Value::List(by_size)),
        ("total_quantity", Value::Int(total)),
    ]))
}

pub(crate) fn quote_inventory(drawing: &Pattern, drafting: &str, scope: QuoteScope) -> Value {
    let QuoteScope {
        materials,
        measurements,
        sewing,
        seam_allowances,
        notions,
        issue,
        order_quantities,
    } = scope;
    let materials = materials.as_ref().map(|scope| &scope.record);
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
            if piece.size.trim().is_empty() {
                blocking_fields.push(Value::Text(format!("pieces[{}].size", piece.name)));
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
    let measurements = match measurements {
        Some(chart) => {
            blocking_fields.extend(chart.unresolved.into_iter().map(Value::Text));
            chart.record
        }
        None => {
            blocking_fields.push(text("release_ease.mappings"));
            open()
        }
    };
    blocking_fields.extend(sewing.unresolved.into_iter().map(Value::Text));
    let notions = match notions {
        Some(notions) => {
            blocking_fields.extend(
                notions
                    .unresolved
                    .into_iter()
                    .map(|name| Value::Text(format!("release_notions[{name}]"))),
            );
            notions.record
        }
        None => {
            blocking_fields.push(text("release_notions"));
            open()
        }
    };
    let issue = issue.unwrap_or_else(|| {
        blocking_fields.push(text("quote_issue"));
        open()
    });
    let repairs: Vec<_> = drawing
        .repairs
        .iter()
        .map(sc_artifacts::Repair::to_value)
        .collect();
    if !repairs.is_empty() {
        blocking_fields.push(text("reference_repairs"));
    }
    let completeness = if blocking_fields.is_empty() {
        "passed"
    } else {
        "blocked"
    };
    let mut report: BTreeMap<_, _> = [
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
        ("quote_issue", issue),
        ("inventory_state", text(state.token())),
        ("package_completeness", text(completeness)),
        ("quantity_scope", text("per_garment")),
        ("approval", text("unapproved")),
        ("pieces", Value::List(pieces)),
        ("points_of_measure", measurements),
        ("sewing", sewing.record),
        ("seam_allowances", seam_allowances),
        ("notions", notions),
        ("reference_repairs", Value::List(repairs)),
        ("blocking_fields", Value::List(blocking_fields)),
    ]
    .into_iter()
    .map(|(field, value)| (field.to_owned(), value))
    .collect();
    if let Some(order) = order_quantities {
        report.insert("order_quantities".to_owned(), order);
    }
    Value::Object(report)
}

fn quote_sizes(description: &BTreeMap<String, Value>) -> Result<Vec<Size>, String> {
    if description.contains_key("sizes") {
        Ok(crate::family::sizes_of(description)?.list)
    } else {
        Ok(vec![Size {
            name: description
                .get("size")
                .and_then(Value::as_text)
                .ok_or("the quote needs a named sample size")?
                .to_owned(),
            inputs: BTreeMap::new(),
        }])
    }
}

pub(crate) fn quote_pom_chart(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
    mut evaluated: impl FnMut(&Size) -> Result<(Vec<Input>, Lengths), String>,
) -> Result<Option<DeclarationScope>, String> {
    if !description.contains_key("release_ease") {
        return Ok(None);
    }
    let sizes = quote_sizes(description)?;
    let mut source = None;
    let mut instructions = BTreeMap::new();
    let mut unresolved = Vec::new();
    let mut rows = Vec::with_capacity(sizes.len());
    for size in &sizes {
        if size.name.trim().is_empty() {
            return Err("the quote needs a nonblank size name".to_owned());
        }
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
        let mut measurements = BTreeMap::new();
        for mapping in mappings {
            let record = mapping.as_object().ok_or("the quote needs a POM record")?;
            let name = record
                .get("garment_pom")
                .and_then(Value::as_text)
                .ok_or("the quote needs a named garment POM")?;
            let um = record
                .get("garment_pom_um")
                .and_then(Value::as_int)
                .ok_or("the quote needs a garment POM in whole micrometres")?;
            measurements.insert(name.to_owned(), Value::Int(um));
            if rows.is_empty() {
                let measurement = record.get("measurement").cloned().unwrap_or_else(|| {
                    unresolved.push(format!("release_ease.mappings[{name}].measurement"));
                    open()
                });
                instructions.insert(name.to_owned(), measurement);
            }
        }
        rows.push(object([
            ("size", text(&size.name)),
            ("measurements_um", Value::Object(measurements)),
        ]));
        source.get_or_insert_with(|| Value::Object(fields(scope, &["id", "source", "revision"])));
    }
    Ok(source.map(|source| DeclarationScope {
        record: object([
            ("state", text(State::Known.token())),
            ("method", text("recipe_regeneration")),
            ("source", source),
            ("sizes", Value::List(rows)),
            ("instructions", Value::Object(instructions)),
        ]),
        unresolved,
    }))
}
