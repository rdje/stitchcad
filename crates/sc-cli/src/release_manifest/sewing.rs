//! A construction account built from walked spans and authored attachments.
use super::{object, open, text, DeclarationScope};
use sc_artifacts::{walk, AttachmentMethod, Pattern, WalkReport, WALK_TOLERANCE};
use sc_constraints::Rational;
use sc_profiles::{decimal_text, parse_decimal, State};
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

struct Attachment<'a> {
    method: AttachmentMethod,
    target: &'a str,
}

pub(crate) fn stitch_settings(value: &Value) -> Result<Value, &'static str> {
    let fields = value.as_object().ok_or("stitch must be an object")?;
    let stitch_type = fields
        .get("type")
        .and_then(Value::as_text)
        .filter(|value| !value.trim().is_empty())
        .ok_or("stitch.type must name a stitch type")?;
    let density = match fields.get("spi") {
        Some(Value::Int(value)) => Some(Rational::int(*value)),
        Some(Value::Text(value)) => parse_decimal(value),
        _ => None,
    }
    .filter(|value| value.numerator() > 0)
    .and_then(decimal_text)
    .ok_or("stitch.spi must be a positive whole number or exact decimal text")?;
    if fields.len() != 2 {
        return Err("stitch has type and spi");
    }
    Ok(object([
        ("type", text(stitch_type)),
        ("spi", Value::Text(density)),
    ]))
}

pub(crate) fn quote_stitch_scope(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
) -> Result<DeclarationScope, String> {
    let mut declared = BTreeMap::new();
    for row in description
        .get("seams")
        .and_then(Value::as_list)
        .unwrap_or_default()
    {
        let fields = row.as_object().ok_or("a seam must be an object")?;
        let name = fields
            .get("name")
            .and_then(Value::as_text)
            .ok_or("a seam needs a name")?;
        if declared.insert(name, fields.get("stitch")).is_some() {
            return Err(format!("more than one seam is named {name}"));
        }
    }
    let mut unresolved = Vec::new();
    let mut seams = BTreeMap::new();
    for seam in &drawing.seams {
        let stitch = declared
            .remove(seam.name.as_str())
            .flatten()
            .map(stitch_settings)
            .transpose()
            .map_err(|error| format!("seams[{}].{error}", seam.name))?;
        let stitch = stitch.unwrap_or_else(|| {
            unresolved.push(format!("seams[{}].stitch", seam.name));
            open()
        });
        seams.insert(
            seam.name.clone(),
            object([
                ("side_a", text(&seam.a.piece)),
                ("side_b", text(&seam.b.piece)),
                ("stitch", stitch),
            ]),
        );
    }
    for name in declared.keys() {
        unresolved.push(format!("seams[{name}]"));
        seams.insert((*name).to_owned(), open());
    }
    let walks = walk(drawing).map_err(|error| format!("{}: {}", error.seam, error.message))?;
    unresolved.extend(
        walks.iter().filter_map(|report| {
            walk_refusal(report).map(|_| format!("seams[{}].walk", report.seam))
        }),
    );
    let state = if unresolved.is_empty() {
        State::Known
    } else {
        State::Unknown
    };
    Ok(DeclarationScope {
        record: object([
            ("state", text(state.token())),
            ("seams", Value::Object(seams)),
            (
                "walks",
                Value::List(walks.iter().map(WalkReport::to_value).collect()),
            ),
        ]),
        unresolved,
    })
}

pub(crate) fn check_attachments(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
) -> Result<(), String> {
    attachments(drawing, description).map(drop)
}

pub(crate) fn sewing_scope(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
) -> Result<Option<DeclarationScope>, String> {
    let mut attached = attachments(drawing, description)?;
    if attached.is_empty() && drawing.seams.is_empty() {
        return Ok(None);
    }
    let mut names = BTreeSet::new();
    let mut sewn = BTreeMap::<&str, Vec<&str>>::new();
    for seam in &drawing.seams {
        if !names.insert(&seam.name) {
            return Err(format!("more than one seam is named {}", seam.name));
        }
        sewn.entry(&seam.a.piece).or_default().push(&seam.name);
        if seam.a.piece != seam.b.piece {
            sewn.entry(&seam.b.piece).or_default().push(&seam.name);
        }
    }
    let reports = walk(drawing).map_err(|error| format!("{}: {}", error.seam, error.message))?;
    if let Some(message) = reports.iter().find_map(walk_refusal) {
        return Err(message);
    }
    let mut unresolved_pieces = Vec::new();
    let mut pieces = BTreeMap::new();
    for piece in &drawing.pieces {
        let spans = sewn.remove(piece.name.as_str()).unwrap_or_default();
        let attachment = attached.remove(piece.name.as_str());
        let mut record = BTreeMap::new();
        if spans.is_empty() && attachment.is_none() {
            unresolved_pieces.push(piece.name.clone());
            record.insert("state".to_owned(), text(State::Unknown.token()));
        } else {
            record.insert("state".to_owned(), text(State::Known.token()));
            if !spans.is_empty() {
                let mut spans = spans;
                spans.sort_unstable();
                record.insert(
                    "spans".to_owned(),
                    Value::List(spans.into_iter().map(text).collect()),
                );
            }
            if let Some(attachment) = attachment {
                record.insert(
                    "attachment".to_owned(),
                    object([
                        ("method", text(attachment.method.token())),
                        ("to", text(attachment.target)),
                    ]),
                );
            }
        }
        pieces.insert(piece.name.clone(), Value::Object(record));
    }
    let state = if unresolved_pieces.is_empty() {
        State::Known
    } else {
        State::Unknown
    };
    Ok(Some(DeclarationScope {
        record: object([
            ("state", text(state.token())),
            ("design_revision", text(&drawing.revision)),
            ("pieces", Value::Object(pieces)),
            ("walk_tolerance_um", Value::Int(WALK_TOLERANCE)),
            (
                "walks",
                Value::List(
                    reports
                        .iter()
                        .map(sc_artifacts::WalkReport::to_value)
                        .collect(),
                ),
            ),
        ]),
        unresolved: unresolved_pieces,
    }))
}

fn walk_refusal(report: &WalkReport) -> Option<String> {
    if report.a_length <= 0 || report.b_length <= 0 {
        return Some(format!(
            "seam {} needs positive lengths on both sides",
            report.seam
        ));
    }
    (report.finding == "defect").then(|| {
        format!(
            "seam {} differs from its declared ease by {} micrometres",
            report.seam, report.unexplained
        )
    })
}

fn attachments<'a>(
    drawing: &Pattern,
    description: &'a BTreeMap<String, Value>,
) -> Result<BTreeMap<&'a str, Attachment<'a>>, String> {
    let rows = description
        .get("pieces")
        .and_then(Value::as_list)
        .ok_or("the draft must declare its pieces")?;
    let mut authored = BTreeMap::new();
    let pieces: BTreeSet<_> = drawing
        .pieces
        .iter()
        .map(|piece| piece.name.as_str())
        .collect();
    for row in rows.iter().filter_map(Value::as_object) {
        let Some(value) = row.get("attachment") else {
            continue;
        };
        let piece = row
            .get("name")
            .and_then(Value::as_text)
            .ok_or("the attachment must name its piece")?;
        let field = format!("pieces[{piece}].attachment");
        if !pieces.contains(piece) {
            return Err(format!("{field} must belong to a drawn piece"));
        }
        let attachment = value
            .as_object()
            .ok_or_else(|| format!("{field} must be an object"))?;
        let method = attachment
            .get("method")
            .and_then(Value::as_text)
            .and_then(AttachmentMethod::from_token)
            .ok_or_else(|| format!("{field}.method must be fused"))?;
        let target = attachment
            .get("to")
            .and_then(Value::as_text)
            .filter(|&target| target != piece && pieces.contains(target))
            .ok_or_else(|| format!("{field}.to must name another drawn piece"))?;
        if attachment.len() != 2 {
            return Err(format!("{field} has method and to"));
        }
        authored.insert(piece, Attachment { method, target });
    }
    Ok(authored)
}
