//! Identity bindings held with the authored draft and restored with its history.

use super::{draft_pieces, Fields};
use crate::design::DYNAMIC_ID_BASE;
use sc_core::ontology::EntityId;
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

const PIECE_IDS: &str = "piece_identities";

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
        let text = stored
            .get(name)
            .and_then(Value::as_text)
            .ok_or_else(|| format!("missing saved identity for {name}"))?;
        let id = text
            .parse::<EntityId>()
            .ok()
            .filter(|id| id.to_string() == text)
            .ok_or_else(|| format!("invalid saved identity for {name}"))?;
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

pub(crate) fn validate_piece_ids(
    document: &Fields,
    design: EntityId,
    issued: u128,
) -> Result<(), String> {
    for (name, id) in saved_piece_ids(document)? {
        let ordinal = id.as_bits().wrapping_sub(design.as_bits());
        if ordinal <= DYNAMIC_ID_BASE || ordinal > issued {
            return Err(format!(
                "the saved counter did not issue the identity for {name}"
            ));
        }
    }
    Ok(())
}

pub(crate) fn bind_piece_ids(
    mut document: Fields,
    previous: Option<&Fields>,
    mut fresh: impl FnMut() -> Result<EntityId, String>,
) -> Result<Fields, String> {
    if let Some(supplied) = document.remove(PIECE_IDS) {
        if previous.and_then(|draft| draft.get(PIECE_IDS)) != Some(&supplied) {
            return Err("the session assigns piece identities".to_owned());
        }
    }
    if previous == Some(&document) {
        return Ok(document);
    }
    let retained = previous
        .map(saved_piece_ids)
        .transpose()?
        .unwrap_or_default();
    let bindings = draft_pieces(&document)?
        .map(|piece| {
            let name = piece?.name;
            let id = match retained.get(name) {
                Some(&id) => id,
                None => fresh()?,
            };
            Ok((name.to_owned(), Value::Text(id.to_string())))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    document.insert(PIECE_IDS.to_owned(), Value::Object(bindings));
    Ok(document)
}
