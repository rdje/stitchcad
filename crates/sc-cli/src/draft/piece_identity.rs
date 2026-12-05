//! Identity bindings held with the authored draft and restored with its history.

use super::material_catalog::{bind_properties, validated_ids, MATERIAL_BINDINGS};
use super::piece_copies::{bind_copy_ids, saved_copy_ids, COPY_IDENTITIES};
use super::{draft_pieces, edges::topology_edits, slash_spreads, Fields};
use crate::design::DYNAMIC_ID_BASE;
use sc_core::ontology::EntityId;
use sc_store::Value;
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};

const PIECE_IDS: &str = "piece_identities";
const EDGE_DECLARATIONS: &str = "edge_declarations";
const EDGE_EDIT_OPERATIONS: &str = "edge_edit_operations";
const SPREAD_OPENINGS: &str = "spread_openings";
const SPREAD_SPLITS: &str = "spread_splits";
const IDENTITY_FIELDS: [&str; 7] = [
    PIECE_IDS,
    EDGE_DECLARATIONS,
    EDGE_EDIT_OPERATIONS,
    SPREAD_OPENINGS,
    SPREAD_SPLITS,
    COPY_IDENTITIES,
    MATERIAL_BINDINGS,
];

pub(super) fn canonical_id(value: &Value) -> Option<EntityId> {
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

pub(super) fn edge_edit_operations(
    document: &Fields,
) -> Result<BTreeMap<&str, Vec<EntityId>>, String> {
    saved_operation_lists(document, EDGE_EDIT_OPERATIONS, "edge edit operation")
}

pub(super) fn spread_openings(document: &Fields) -> Result<BTreeMap<&str, Vec<EntityId>>, String> {
    saved_operation_lists(document, SPREAD_OPENINGS, "spread opening")
}

pub(super) fn spread_splits(document: &Fields) -> Result<BTreeMap<&str, Vec<EntityId>>, String> {
    saved_operation_lists(document, SPREAD_SPLITS, "spread split")
}

fn saved_operation_lists<'a>(
    document: &'a Fields,
    field: &str,
    label: &str,
) -> Result<BTreeMap<&'a str, Vec<EntityId>>, String> {
    let Some(stored) = document.get(field) else {
        return Ok(BTreeMap::new());
    };
    stored
        .as_object()
        .ok_or_else(|| format!("{label}s must be an object"))?
        .iter()
        .map(|(name, value)| {
            let operations = value
                .as_list()
                .ok_or_else(|| format!("{label}s for {name} must be a list"))?;
            let identities = operations
                .iter()
                .map(|value| {
                    canonical_id(value).ok_or_else(|| format!("invalid {label} for {name}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok((name.as_str(), identities))
        })
        .collect()
}

pub(crate) fn validate_draft_ids(
    document: &Fields,
    design: EntityId,
    issued: u128,
) -> Result<(), String> {
    let declarations = edge_declarations(document)?;
    let edits = edge_edit_operations(document)?;
    let openings = spread_openings(document)?;
    let splits = spread_splits(document)?;
    let has_edits = document.contains_key(EDGE_EDIT_OPERATIONS);
    let has_openings = document.contains_key(SPREAD_OPENINGS);
    let has_splits = document.contains_key(SPREAD_SPLITS);
    if has_splits
        && (!has_openings
            || splits.len() != openings.len()
            || openings
                .iter()
                .any(|(name, ids)| splits.get(name).map(Vec::len) != Some(ids.len())))
    {
        return Err("spread splits do not match the saved spread openings".to_owned());
    }
    if has_openings && !has_edits {
        return Err("spread openings need bound edge edit operations".to_owned());
    }
    if document.contains_key(EDGE_DECLARATIONS) || has_edits {
        let mut sources = 0;
        let mut spread_sources = 0;
        for piece in draft_pieces(document)? {
            let piece = piece?;
            if piece.mirror_of.is_none() {
                sources += 1;
                if !declarations.contains_key(piece.name) {
                    return Err(format!("missing edge declaration for {}", piece.name));
                }
                if has_edits && !edits.contains_key(piece.name) {
                    return Err(format!("missing edge edit operations for {}", piece.name));
                }
                let spreads = slash_spreads(piece.fields);
                if has_openings && !spreads.is_empty() {
                    spread_sources += 1;
                    if openings.get(piece.name).map(Vec::len) != Some(spreads.len()) {
                        return Err(format!("spread opening count disagrees for {}", piece.name));
                    }
                }
            }
        }
        if declarations.len() != sources {
            return Err("an edge declaration has no source piece".to_owned());
        }
        if has_edits && edits.len() != sources {
            return Err("edge edit operations have no source piece".to_owned());
        }
        if has_openings && openings.len() != spread_sources {
            return Err("a spread opening has no authored spread".to_owned());
        }
    }
    let mut seen = BTreeSet::new();
    let edits = edits
        .into_iter()
        .flat_map(|(name, operations)| operations.into_iter().map(move |id| (name, id)));
    let openings = openings
        .into_iter()
        .flat_map(|(name, operations)| operations.into_iter().map(move |id| (name, id)));
    let splits = splits
        .into_iter()
        .flat_map(|(name, operations)| operations.into_iter().map(move |id| (name, id)));
    let copies = saved_copy_ids(document)?
        .into_iter()
        .flat_map(|(name, ids)| ids.into_values().map(move |id| (name, id)));
    for (name, id) in saved_piece_ids(document)?
        .into_iter()
        .chain(declarations)
        .chain(edits)
        .chain(openings)
        .chain(splits)
        .chain(copies)
        .chain(
            validated_ids(document)?
                .into_iter()
                .map(|id| ("material property", id)),
        )
    {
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

fn retained_edit_prefix<'a>(
    previous_source: &Fields,
    proposed: &[(&Value, usize)],
    operations: &'a [EntityId],
) -> &'a [EntityId] {
    let Ok(previous) = topology_edits(previous_source) else {
        return &[];
    };
    if previous.iter().map(|(_, count)| count).sum::<usize>() != operations.len() {
        return &[];
    }
    let retained = previous
        .iter()
        .zip(proposed)
        .take_while(|(before, after)| before == after)
        .map(|((_, count), _)| count)
        .sum::<usize>();
    operations.get(..retained).unwrap_or_default()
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

fn operation_list(
    retained: &[EntityId],
    count: usize,
    fresh: &mut impl FnMut() -> Result<EntityId, String>,
) -> Result<Value, String> {
    let mut ids = retained
        .iter()
        .map(|id| Value::Text(id.to_string()))
        .collect::<Vec<_>>();
    for _ in ids.len()..count {
        ids.push(Value::Text(fresh()?.to_string()));
    }
    Ok(Value::List(ids))
}

pub(crate) enum DraftBindingError {
    DuplicatePiece(String),
    Invalid(String),
}

impl From<String> for DraftBindingError {
    fn from(message: String) -> Self {
        Self::Invalid(message)
    }
}

pub(crate) fn bind_draft_ids(
    mut document: Fields,
    previous: Option<&Fields>,
    mut fresh: impl FnMut() -> Result<EntityId, String>,
) -> Result<Fields, DraftBindingError> {
    for field in IDENTITY_FIELDS {
        if let Some(supplied) = document.remove(field) {
            if previous.and_then(|draft| draft.get(field)) != Some(&supplied) {
                return Err(format!("the session assigns {field}").into());
            }
        }
    }
    if let Some(previous) = previous {
        let source = previous
            .iter()
            .filter(|(field, _)| !IDENTITY_FIELDS.contains(&field.as_str()));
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
    let prior_edits = previous
        .map(edge_edit_operations)
        .transpose()?
        .unwrap_or_default();
    let prior_openings = previous
        .map(spread_openings)
        .transpose()?
        .unwrap_or_default();
    let prior_splits = previous.map(spread_splits).transpose()?.unwrap_or_default();
    let mut prior_sources = BTreeMap::new();
    if let Some(previous) = previous.filter(|_| !prior_declarations.is_empty()) {
        for piece in draft_pieces(previous)? {
            let piece = piece?;
            prior_sources.insert(piece.name, piece.fields);
        }
    }
    let mut bindings = BTreeMap::new();
    let mut declarations = BTreeMap::new();
    let mut edit_operations = BTreeMap::new();
    let mut openings = BTreeMap::new();
    let mut splits = BTreeMap::new();
    for piece in draft_pieces(&document)? {
        let piece = piece?;
        let binding = match bindings.entry(piece.name.to_owned()) {
            Entry::Vacant(binding) => binding,
            Entry::Occupied(binding) => {
                return Err(DraftBindingError::DuplicatePiece(binding.key().clone()));
            }
        };
        let id = match retained.get(piece.name) {
            Some(&id) => id,
            None => fresh()?,
        };
        binding.insert(Value::Text(id.to_string()));
        if piece.mirror_of.is_none() {
            let previous_source = prior_sources
                .get(piece.name)
                .filter(|before| same_boundary(before, piece.fields));
            let retained_declaration = previous_source
                .and_then(|_| prior_declarations.get(piece.name))
                .copied();
            let declaration = match retained_declaration {
                Some(id) => id,
                None => fresh()?,
            };
            declarations.insert(piece.name.to_owned(), Value::Text(declaration.to_string()));
            let edits = topology_edits(piece.fields)?;
            let retained_edits = previous_source
                .zip(prior_edits.get(piece.name))
                .map_or(&[][..], |(source, prior)| {
                    retained_edit_prefix(source, &edits, prior)
                });
            let operation_count = edits.iter().map(|(_, count)| count).sum::<usize>();
            edit_operations.insert(
                piece.name.to_owned(),
                operation_list(retained_edits, operation_count, &mut fresh)?,
            );

            let spreads = slash_spreads(piece.fields);
            if !spreads.is_empty() {
                let retained = previous_source
                    .filter(|_| {
                        retained_declaration.is_some()
                            && retained_edits.len() == operation_count
                            && prior_edits.get(piece.name).map(Vec::len) == Some(operation_count)
                    })
                    .zip(prior_openings.get(piece.name))
                    .map_or(&[][..], |(source, prior)| {
                        let prefix = slash_spreads(source)
                            .iter()
                            .zip(spreads)
                            .take_while(|(before, after)| before == after)
                            .count();
                        prior.get(..prefix).unwrap_or_default()
                    });
                let retained_splits = prior_splits
                    .get(piece.name)
                    .and_then(|ids| ids.get(..retained.len()))
                    .unwrap_or_default();
                openings.insert(
                    piece.name.to_owned(),
                    operation_list(retained, spreads.len(), &mut fresh)?,
                );
                splits.insert(
                    piece.name.to_owned(),
                    operation_list(retained_splits, spreads.len(), &mut fresh)?,
                );
            }
        }
    }
    document.insert(PIECE_IDS.to_owned(), Value::Object(bindings));
    document.insert(EDGE_DECLARATIONS.to_owned(), Value::Object(declarations));
    document.insert(
        EDGE_EDIT_OPERATIONS.to_owned(),
        Value::Object(edit_operations),
    );
    if !openings.is_empty() {
        document.insert(SPREAD_OPENINGS.to_owned(), Value::Object(openings));
        document.insert(SPREAD_SPLITS.to_owned(), Value::Object(splits));
    }
    bind_copy_ids(&mut document, previous, &mut fresh)?;
    bind_properties(&mut document, previous, &mut fresh)?;
    Ok(document)
}
