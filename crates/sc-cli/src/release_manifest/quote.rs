//! Read-only piece and fabric inventory for a draft quote pack.
use super::{object, open, piece_material_preview, text};
use sc_artifacts::Pattern;
use sc_profiles::State;
use sc_store::Value;

pub(crate) fn quote_inventory(
    drawing: &Pattern,
    materials: Option<&Value>,
    drafting: &str,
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
        ("blocking_fields", Value::List(blocking_fields)),
    ])
}
