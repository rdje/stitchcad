//! Resolve declared fasteners against the current drawing's construction geometry.
use super::{object, text, Kind, Placement};
use crate::draft::{point_along, ratio};
use sc_artifacts::{stretch, Pattern, SeamSide};
use sc_geometry::Point;
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn placements<'a>(
    drawing: &'a Pattern,
    description: &'a BTreeMap<String, Value>,
    mut resolve_length: impl FnMut(&str) -> Result<i64, String>,
) -> Result<Vec<Placement<'a>>, String> {
    let Some(value) = description.get("release_fasteners") else {
        return Ok(Vec::new());
    };
    let listed = value
        .as_list()
        .ok_or("release_fasteners must list closure placements")?;
    let mut occupied_seams = BTreeSet::new();
    let mut placed = Vec::new();
    for (index, item) in listed.iter().enumerate() {
        let fields = item
            .as_object()
            .ok_or_else(|| format!("release_fasteners[{index}] must be an object"))?;
        let read = |key| {
            fields
                .get(key)
                .and_then(Value::as_text)
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| format!("release_fasteners[{index}] needs {key} as text"))
        };
        let name = read("name")?;
        if read("kind")? != Kind::CentredZipper.token() || fields.len() != 4 {
            return Err(format!(
                "release_fasteners[{name}] needs name, kind centred_zipper, seam and length"
            ));
        }
        let seam_name = read("seam")?;
        let length_name = read("length")?;
        let fail = |message| format!("release_fasteners[{name}]: {message}");
        let opening = resolve_length(length_name).map_err(fail)?;
        if opening <= 0 {
            return Err(fail("the zipper length must be positive".to_owned()));
        }
        let mut seams = drawing.seams.iter().filter(|seam| seam.name == seam_name);
        let seam = seams
            .next()
            .ok_or_else(|| fail(format!("no live seam is named {seam_name}")))?;
        if seams.next().is_some() {
            return Err(fail(format!("more than one seam is named {seam_name}")));
        }
        if !occupied_seams.insert(seam_name) {
            return Err(fail(format!("seam {seam_name} already has a zipper")));
        }
        if seam.ease != 0 || seam.a.piece == seam.b.piece {
            return Err(fail(
                "a centred zipper needs zero ease between two pieces".to_owned(),
            ));
        }
        let a = zipper_side(drawing, &seam.a, opening).map_err(fail)?;
        let b = zipper_side(drawing, &seam.b, opening).map_err(fail)?;
        placed.push(Placement {
            name,
            kind: Kind::CentredZipper,
            pieces: [&seam.a.piece, &seam.b.piece],
            geometry: object([
                ("seam", text(seam_name)),
                ("length_source", text(length_name)),
                ("length_um", Value::Int(opening)),
                ("a", a),
                ("b", b),
            ]),
        });
    }
    Ok(placed)
}

fn zipper_side(drawing: &Pattern, side: &SeamSide, opening: i64) -> Result<Value, String> {
    let piece = drawing
        .pieces
        .iter()
        .find(|piece| piece.name == side.piece)
        .ok_or_else(|| format!("no drawn piece is named {}", side.piece))?;
    let walked = stretch(&piece.sew, side.from, side.to)
        .ok_or_else(|| format!("the seam is off {}'s sew boundary", side.piece))?;
    let delta = |a: Point, b: Point| (i128::from(b.x() - a.x()), i128::from(b.y() - a.y()));
    let (dx, dy) = delta(side.from, side.to);
    let straight = walked.windows(2).all(|pair| {
        let [a, b] = pair else { return true };
        let (sx, sy) = delta(*a, *b);
        dx * sy == dy * sx && dx * sx + dy * sy >= 0
    });
    if !straight {
        return Err(format!(
            "the zipper seam on {} must be straight",
            side.piece
        ));
    }
    if dx * dx + dy * dy < i128::from(opening).pow(2) {
        return Err(format!(
            "the zipper is longer than its seam on {}",
            side.piece
        ));
    }
    let stop = point_along(&walked, ratio(opening))?;
    let point = |at: Point| Value::List(vec![Value::Int(at.x()), Value::Int(at.y())]);
    Ok(object([
        ("piece", text(&side.piece)),
        ("from", point(side.from)),
        ("to", point(stop)),
    ]))
}
