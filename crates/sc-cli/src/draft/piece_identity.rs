//! Identity bindings held with the authored draft and restored with its history.

use super::{draft_pieces, Fields};
use crate::design::DYNAMIC_ID_BASE;
use sc_core::ontology::EntityId;
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

const PIECE_IDS: &str = "piece_identities";
const EDGE_DECLARATIONS: &str = "edge_declarations";

fn canonical_id(value: &Value) -> Option<EntityId> {
    let text = value.as_text()?;
    let id = text.parse::<EntityId>().ok()?;
    (id.to_string() == text).then_some(id)
}

pub(super) fn saved_piece_ids(document: &Fields) -> Result<BTreeMap<&str, EntityId>, String> {
    let Some(stored) = document.get(PIECE_IDS) else {
        return Ok(BTreeMap::new());
    };
    let stored = stored
        .as_object()
        .ok_or("piece identities must be an object")?;
    let mut identities = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for piece in draft_pieces(document)? {
        let name = piece?.name;
        let id = stored
            .get(name)
            .and_then(canonical_id)
            .ok_or_else(|| format!("missing or invalid saved identity for {name}"))?;
        if !seen.insert(id) {
            return Err(format!("repeated saved piece identity for {name}"));
        }
        identities.insert(name, id);
    }
    if identities.len() != stored.len() {
        return Err("a saved identity has no authored piece".to_owned());
    }
    Ok(identities)
}

pub(super) fn edge_declarations(document: &Fields) -> Result<BTreeMap<&str, EntityId>, String> {
    let Some(stored) = document.get(EDGE_DECLARATIONS) else {
        return Ok(BTreeMap::new());
    };
    stored
        .as_object()
        .ok_or("edge declarations must be an object")?
        .iter()
        .map(|(name, value)| {
            canonical_id(value)
                .map(|id| (name.as_str(), id))
                .ok_or_else(|| format!("invalid edge declaration for {name}"))
        })
        .collect()
}

pub(crate) fn validate_draft_ids(
    document: &Fields,
    design: EntityId,
    issued: u128,
) -> Result<(), String> {
    let declarations = edge_declarations(document)?;
    if document.contains_key(EDGE_DECLARATIONS) {
        let mut sources = 0;
        for piece in draft_pieces(document)? {
            let piece = piece?;
            if piece.mirror_of.is_none() {
                sources += 1;
                if !declarations.contains_key(piece.name) {
                    return Err(format!("missing edge declaration for {}", piece.name));
                }
            }
        }
        if declarations.len() != sources {
            return Err("an edge declaration has no source piece".to_owned());
        }
    }
    let mut seen = BTreeSet::new();
    for (name, id) in saved_piece_ids(document)?.into_iter().chain(declarations) {
        let ordinal = id.as_bits().wrapping_sub(design.as_bits());
        if ordinal <= DYNAMIC_ID_BASE || ordinal > issued {
            return Err(format!(
                "the saved counter did not issue the identity for {name}"
            ));
        }
        if !seen.insert(id) {
            return Err(format!("a draft identity repeats at {name}"));
        }
    }
    Ok(())
}

fn edge_name(edge: &Value) -> Option<&str> {
    edge.as_object()?.get("name")?.as_text()
}

fn same_boundary(before: &Fields, after: &Fields) -> bool {
    let (Some(before), Some(after)) = (
        before.get("edges").and_then(Value::as_list),
        after.get("edges").and_then(Value::as_list),
    ) else {
        return false;
    };
    before.len() == after.len()
        && before.iter().zip(after).all(|(before, after)| {
            match (edge_name(before), edge_name(after)) {
                (Some(before), Some(after)) => before == after,
                _ => before == after,
            }
        })
}

pub(crate) fn bind_draft_ids(
    mut document: Fields,
    previous: Option<&Fields>,
    mut fresh: impl FnMut() -> Result<EntityId, String>,
) -> Result<Fields, String> {
    for field in [PIECE_IDS, EDGE_DECLARATIONS] {
        if let Some(supplied) = document.remove(field) {
            if previous.and_then(|draft| draft.get(field)) != Some(&supplied) {
                return Err(format!("the session assigns {field}"));
            }
        }
    }
    if let Some(previous) = previous {
        let source = previous.iter().filter(|(field, _)| {
            field.as_str() != PIECE_IDS && field.as_str() != EDGE_DECLARATIONS
        });
        if source.eq(&document) {
            return Ok(previous.clone());
        }
    }
    let retained = previous
        .map(saved_piece_ids)
        .transpose()?
        .unwrap_or_default();
    let prior_declarations = previous
        .map(edge_declarations)
        .transpose()?
        .unwrap_or_default();
    let mut prior_sources = BTreeMap::new();
    if let Some(previous) = previous.filter(|_| !prior_declarations.is_empty()) {
        for piece in draft_pieces(previous)? {
            let piece = piece?;
            prior_sources.insert(piece.name, piece.fields);
        }
    }
    let mut bindings = BTreeMap::new();
    let mut declarations = BTreeMap::new();
    for piece in draft_pieces(&document)? {
        let piece = piece?;
        let id = match retained.get(piece.name) {
            Some(&id) => id,
            None => fresh()?,
        };
        bindings.insert(piece.name.to_owned(), Value::Text(id.to_string()));
        if piece.mirror_of.is_none() {
            let retained = prior_declarations.get(piece.name).copied().filter(|_| {
                prior_sources
                    .get(piece.name)
                    .is_some_and(|before| same_boundary(before, piece.fields))
            });
            let declaration = match retained {
                Some(id) => id,
                None => fresh()?,
            };
            declarations.insert(piece.name.to_owned(), Value::Text(declaration.to_string()));
        }
    }
    document.insert(PIECE_IDS.to_owned(), Value::Object(bindings));
    document.insert(EDGE_DECLARATIONS.to_owned(), Value::Object(declarations));
    Ok(document)
}
