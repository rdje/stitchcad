//! Physical copy declarations and their saved identities.
use super::{draft_pieces, piece_identity::canonical_id, Fields};
use sc_core::ontology::{
    CopyOrientation, CutCopy, CutCopyDefinition, CutPlan, EntityId, PieceInventory,
};
use sc_profiles::State;
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const COPY_IDENTITIES: &str = "cut_copy_identities";
type CopyIds<'a> = BTreeMap<&'a str, BTreeMap<&'a str, EntityId>>;

struct CopyDeclaration<'a> {
    name: &'a str,
    orientation: CopyOrientation,
}

fn declarations(fields: &Fields) -> Result<Option<Vec<CopyDeclaration<'_>>>, String> {
    let Some(value) = fields.get("cut_copies") else {
        return Ok(None);
    };
    let mut names = BTreeSet::new();
    let copies = value.as_list().ok_or("cut_copies must be a list")?;
    copies
        .iter()
        .map(|value| {
            let fields = value.as_object().ok_or("a cut copy must be an object")?;
            if fields.len() != 2 {
                return Err("give a cut copy name and orientation".to_owned());
            }
            let name = fields
                .get("name")
                .and_then(Value::as_text)
                .filter(|name| !name.trim().is_empty())
                .ok_or("a cut copy needs a name")?;
            let orientation = match fields.get("orientation").and_then(Value::as_text) {
                Some("authored") => CopyOrientation::Authored,
                Some("reflected") => CopyOrientation::Reflected,
                _ => return Err(format!("give {name} authored or reflected orientation")),
            };
            if !names.insert(name) {
                return Err(format!("cut copy {name} appears twice"));
            }
            Ok(CopyDeclaration { name, orientation })
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

pub(super) fn saved_copy_ids(document: &Fields) -> Result<CopyIds<'_>, String> {
    let Some(value) = document.get(COPY_IDENTITIES) else {
        return Ok(BTreeMap::new());
    };
    let stored = value
        .as_object()
        .ok_or("cut copy identities must be an object")?;
    let mut mapping = BTreeMap::new();
    for row in draft_pieces(document)? {
        let row = row?;
        let Some(copies) = declarations(row.fields)? else {
            continue;
        };
        let ids = stored
            .get(row.name)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("no cut copy identities for {}", row.name))?;
        if ids.len() != copies.len() {
            return Err(format!(
                "cut copy identities do not match {}'s copy list",
                row.name
            ));
        }
        let ids = copies
            .iter()
            .map(|copy| {
                let id = ids.get(copy.name).and_then(canonical_id).ok_or_else(|| {
                    format!("invalid cut copy identity for {} / {}", row.name, copy.name)
                })?;
                Ok((copy.name, id))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        mapping.insert(row.name, ids);
    }
    if mapping.len() != stored.len() {
        return Err("a cut copy identity has no authored copy list".to_owned());
    }
    Ok(mapping)
}

pub(super) fn bind_copy_ids(
    document: &mut Fields,
    previous: Option<&Fields>,
    fresh: &mut impl FnMut() -> Result<EntityId, String>,
) -> Result<(), String> {
    let prior = previous
        .map(saved_copy_ids)
        .transpose()?
        .unwrap_or_default();
    let mut bindings = BTreeMap::new();
    for row in draft_pieces(document)? {
        let row = row?;
        let Some(copies) = declarations(row.fields)? else {
            continue;
        };
        let previous = prior.get(row.name);
        let ids = copies
            .into_iter()
            .map(|copy| {
                let id = match previous.and_then(|ids| ids.get(copy.name)).copied() {
                    Some(id) => id,
                    None => fresh()?,
                };
                Ok((copy.name.to_owned(), Value::Text(id.to_string())))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        bindings.insert(row.name.to_owned(), Value::Object(ids));
    }
    if !bindings.is_empty() {
        document.insert(COPY_IDENTITIES.to_owned(), Value::Object(bindings));
    }
    Ok(())
}

pub(super) fn cut_plan<'a>(
    document: &'a Fields,
    pieces: &PieceInventory,
) -> Result<(CutPlan, Vec<&'a str>), String> {
    let bindings = saved_copy_ids(document)?;
    let rows = draft_pieces(document)?;
    if rows.len() != pieces.pieces().len() {
        return Err("authored copy lists and validated Pieces have different counts".to_owned());
    }
    let mut definitions = Vec::new();
    let mut names = Vec::new();
    for (row, piece) in rows.zip(pieces.pieces()) {
        let row = row?;
        let definition = piece.definition();
        if row.name != definition.label.name {
            return Err("authored copy lists and validated Pieces are out of order".to_owned());
        }
        let copies = declarations(row.fields)?
            .ok_or_else(|| format!("{}: give the physical cut copies", row.name))?;
        if u32::try_from(copies.len()).ok() != Some(definition.quantity) {
            return Err(format!(
                "{} requests {} copies and declares {}",
                row.name,
                definition.quantity,
                copies.len()
            ));
        }
        let ids = bindings
            .get(row.name)
            .ok_or_else(|| format!("{}: the physical copies have no saved identities", row.name))?;
        for copy in copies {
            let id = ids
                .get(copy.name)
                .copied()
                .ok_or_else(|| format!("{} / {} has no saved identity", row.name, copy.name))?;
            definitions.push(CutCopyDefinition {
                id,
                piece: piece.id(),
                orientation: copy.orientation,
            });
            names.push(copy.name);
        }
    }
    let plan = CutPlan::new(definitions, pieces.pieces()).map_err(|error| error.to_string())?;
    Ok((plan, names))
}

pub(super) fn record(plan: &Result<(CutPlan, Vec<&str>), String>) -> Value {
    let fields = match plan {
        Ok((plan, names)) => {
            let copies = plan
                .copies()
                .iter()
                .zip(names)
                .map(|(copy, name)| copy_record(copy, name))
                .collect();
            BTreeMap::from([
                (
                    "state".to_owned(),
                    Value::Text(State::Known.token().to_owned()),
                ),
                ("copies".to_owned(), Value::List(copies)),
            ])
        }
        Err(reason) => BTreeMap::from([
            (
                "state".to_owned(),
                Value::Text(State::Unknown.token().to_owned()),
            ),
            ("reason".to_owned(), Value::Text(reason.clone())),
        ]),
    };
    Value::Object(fields)
}

pub(super) fn published_rows(document: &Fields, copies: &[CutCopy]) -> Result<Vec<Value>, String> {
    if copies.is_empty() {
        return Ok(vec![]);
    }
    let names: BTreeMap<_, _> = saved_copy_ids(document)?
        .into_values()
        .flatten()
        .map(|(name, id)| (id, name))
        .collect();
    copies
        .iter()
        .map(|copy| {
            let name = names
                .get(&copy.id())
                .ok_or("published copy has no authored name")?;
            Ok(copy_record(copy, name))
        })
        .collect()
}

fn copy_record(copy: &CutCopy, name: &str) -> Value {
    let orientation = match copy.orientation() {
        CopyOrientation::Authored => "authored",
        CopyOrientation::Reflected => "reflected",
    };
    Value::Object(BTreeMap::from([
        ("id".to_owned(), Value::Text(copy.id().to_string())),
        ("name".to_owned(), Value::Text(name.to_owned())),
        ("piece_id".to_owned(), Value::Text(copy.piece().to_string())),
        (
            "orientation".to_owned(),
            Value::Text(orientation.to_owned()),
        ),
    ]))
}
