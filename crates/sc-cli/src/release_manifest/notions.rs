//! Notion counts matched to the physical placements represented by a native drawing.
use super::{object, text, DeclarationScope};
use sc_artifacts::Pattern;
use sc_profiles::State;
use sc_store::Value;
use std::collections::BTreeMap;

pub(crate) fn notion_scope(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
) -> Result<Option<DeclarationScope>, String> {
    let authored = description
        .get("release_notions")
        .map(|value| {
            value
                .as_list()
                .ok_or("release_notions must list the closure notions")
        })
        .transpose()?;
    if authored.is_none() && drawing.buttons.is_empty() {
        return Ok(None);
    }

    let mut declared = BTreeMap::new();
    for (index, item) in authored.unwrap_or_default().iter().enumerate() {
        let (closure, quantity) =
            read_item(item).map_err(|error| format!("release_notions[{index}]: {error}"))?;
        if declared.insert(closure, quantity).is_some() {
            return Err(format!(
                "release_notions lists the closure {closure} more than once"
            ));
        }
    }
    let copies: BTreeMap<_, _> = drawing
        .pieces
        .iter()
        .map(|piece| (piece.name.as_str(), piece.quantity))
        .collect();
    let mut unresolved = Vec::new();
    let mut items = BTreeMap::new();
    for button in &drawing.buttons {
        let button_copies = copies
            .get(button.button_piece.as_str())
            .ok_or("the button piece is absent")?;
        let hole_copies = copies
            .get(button.hole_piece.as_str())
            .ok_or("the buttonhole piece is absent")?;
        let single_pair = *button_copies == 1 && *hole_copies == 1;
        let quantity = declared.remove(button.name.as_str());
        if single_pair && quantity.is_some_and(|quantity| quantity != 1) {
            return Err(format!(
                "release_notions[{}] needs one button for the placed pair",
                button.name
            ));
        }
        let state = if single_pair && quantity.is_some() {
            State::Known
        } else {
            unresolved.push(button.name.clone());
            State::Unknown
        };
        let mut record = BTreeMap::from([
            ("state".to_owned(), text(state.token())),
            ("kind".to_owned(), text("button")),
            (
                "quantity".to_owned(),
                quantity.map_or(Value::Null, Value::Int),
            ),
            (
                "expected_quantity".to_owned(),
                if single_pair {
                    Value::Int(1)
                } else {
                    Value::Null
                },
            ),
            ("placement".to_owned(), button.to_value()),
        ]);
        if !single_pair {
            record.insert("reason".to_owned(), text("physical_copy_unresolved"));
        }
        items.insert(button.name.clone(), Value::Object(record));
    }
    if let Some((&name, _)) = declared.first_key_value() {
        return Err(format!("release_notions names no placed button {name}"));
    }
    let state = if unresolved.is_empty() {
        State::Known
    } else {
        State::Unknown
    };
    Ok(Some(DeclarationScope {
        record: object([
            ("state", text(state.token())),
            ("design_revision", text(&drawing.revision)),
            ("items", Value::Object(items)),
        ]),
        unresolved,
    }))
}

fn read_item(value: &Value) -> Result<(&str, i64), &'static str> {
    let fields = value
        .as_object()
        .ok_or("a notion declaration must be an object")?;
    if fields.get("kind").and_then(Value::as_text) != Some("button") {
        return Err("select button for a native notion declaration");
    }
    let closure = fields
        .get("closure")
        .and_then(Value::as_text)
        .filter(|name| !name.trim().is_empty())
        .ok_or("give the placed button's closure name")?;
    let quantity = fields
        .get("quantity")
        .and_then(Value::as_int)
        .filter(|quantity| *quantity > 0)
        .ok_or("give the notion quantity as a positive integer")?;
    if fields.len() != 3 {
        return Err("a notion declaration has kind, closure and quantity");
    }
    Ok((closure, quantity))
}
