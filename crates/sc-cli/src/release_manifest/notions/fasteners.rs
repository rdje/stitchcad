//! Resolve declared fasteners against the current drawing's construction geometry.
use super::{object, text, Geometry, Kind, Placement};
use crate::draft::{inside, length, point, point_along, ratio, Lengths};
use sc_artifacts::{
    along, stretch, Line, Pattern, PdfFastenerAnchor, PdfHookAndBar, PdfZipper, PdfZipperSide,
    SeamSide,
};
use sc_geometry::{segment_crossing, Point, SegmentCrossing};
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn placements<'a, 'lengths>(
    drawing: &'a Pattern,
    description: &'a BTreeMap<String, Value>,
    evaluated_lengths: impl FnOnce() -> Result<&'lengths Lengths, String>,
) -> Result<Vec<Placement<'a>>, String> {
    let Some(value) = description.get("release_fasteners") else {
        return Ok(Vec::new());
    };
    let listed = value
        .as_list()
        .ok_or("release_fasteners must list closure placements")?;
    let lengths = evaluated_lengths()?;
    let mut occupied_openings = BTreeMap::new();
    let mut occupied_anchors = BTreeSet::new();
    let mut placed = Vec::new();
    for (index, item) in listed.iter().enumerate() {
        let fields = item
            .as_object()
            .ok_or_else(|| format!("release_fasteners[{index}] must be an object"))?;
        let name = required_text(fields, "name")
            .map_err(|error| format!("release_fasteners[{index}]: {error}"))?;
        let kind = fields
            .get("kind")
            .and_then(Value::as_text)
            .and_then(Kind::from_token);
        let placement = match kind {
            Some(Kind::CentredZipper) => {
                centred_zipper(name, drawing, fields, lengths, &mut occupied_openings)
            }
            Some(Kind::HookAndBar) => {
                hook_and_bar(name, drawing, fields, lengths, &mut occupied_anchors)
            }
            _ => Err("select centred_zipper or hook_and_bar for a fastener placement".to_owned()),
        }
        .map_err(|error| format!("release_fasteners[{name}]: {error}"))?;
        placed.push(placement);
    }
    Ok(placed)
}

fn required_text<'a>(fields: &'a BTreeMap<String, Value>, key: &str) -> Result<&'a str, String> {
    fields
        .get(key)
        .and_then(Value::as_text)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("give {key} as text"))
}

fn coordinates(at: Point) -> Value {
    Value::List(vec![Value::Int(at.x()), Value::Int(at.y())])
}

struct ZipperSide<'a> {
    piece: &'a str,
    opening: Line,
}

impl ZipperSide<'_> {
    fn to_value(&self) -> Value {
        object([
            ("piece", text(self.piece)),
            ("from", coordinates(self.opening.from)),
            ("to", coordinates(self.opening.to)),
        ])
    }
}

pub(super) struct Zipper<'a> {
    seam: &'a str,
    length_source: &'a str,
    length: i64,
    sides: [ZipperSide<'a>; 2],
}

impl Zipper<'_> {
    pub(super) fn to_value(&self) -> Value {
        let [a, b] = &self.sides;
        object([
            ("seam", text(self.seam)),
            ("length_source", text(self.length_source)),
            ("length_um", Value::Int(self.length)),
            ("a", a.to_value()),
            ("b", b.to_value()),
        ])
    }

    pub(super) fn pdf(&self, name: &str) -> PdfZipper {
        PdfZipper {
            name: name.to_owned(),
            sides: self.sides.each_ref().map(|side| PdfZipperSide {
                piece: side.piece.to_owned(),
                opening: side.opening,
            }),
        }
    }
}

fn centred_zipper<'a>(
    name: &'a str,
    drawing: &'a Pattern,
    fields: &'a BTreeMap<String, Value>,
    lengths: &Lengths,
    occupied: &mut BTreeMap<&'a str, Vec<Line>>,
) -> Result<Placement<'a>, String> {
    if fields.len() != 4 {
        return Err("a centred zipper has name, kind, seam and length".to_owned());
    }
    let seam_name = required_text(fields, "seam")?;
    let length_name = required_text(fields, "length")?;
    let opening = length(lengths, length_name)?;
    if opening <= 0 {
        return Err("the zipper length must be positive".to_owned());
    }
    let mut seams = drawing.seams.iter().filter(|seam| seam.name == seam_name);
    let seam = seams
        .next()
        .ok_or_else(|| format!("no live seam is named {seam_name}"))?;
    if seams.next().is_some() {
        return Err(format!("more than one seam is named {seam_name}"));
    }
    if seam.ease != 0 || seam.a.piece == seam.b.piece {
        return Err("a centred zipper needs zero ease between two pieces".to_owned());
    }
    let sides = [
        zipper_side(drawing, &seam.a, opening)?,
        zipper_side(drawing, &seam.b, opening)?,
    ];
    for side in &sides {
        let placed = occupied.entry(side.piece).or_default();
        let Line { from, to } = side.opening;
        if placed
            .iter()
            .any(|other| segment_crossing(from, to, other.from, other.to) != SegmentCrossing::Apart)
        {
            return Err(format!(
                "zipper openings on {} must be distinct",
                side.piece
            ));
        }
        placed.push(side.opening);
    }
    Ok(Placement {
        name,
        kind: Kind::CentredZipper,
        pieces: [&seam.a.piece, &seam.b.piece],
        geometry: Geometry::Zipper(Zipper {
            seam: seam_name,
            length_source: length_name,
            length: opening,
            sides,
        }),
    })
}

fn zipper_side<'a>(
    drawing: &Pattern,
    side: &'a SeamSide,
    opening: i64,
) -> Result<ZipperSide<'a>, String> {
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
    Ok(ZipperSide {
        piece: &side.piece,
        opening: Line {
            from: side.from,
            to: stop,
        },
    })
}

struct Anchor<'a> {
    piece: &'a str,
    at: Point,
    toward: Point,
}

impl Anchor<'_> {
    fn to_value(&self) -> Value {
        object([
            ("piece", text(self.piece)),
            ("at_um", coordinates(self.at)),
            ("toward_um", coordinates(self.toward)),
        ])
    }

    fn pdf(&self) -> PdfFastenerAnchor {
        PdfFastenerAnchor {
            piece: self.piece.to_owned(),
            direction: Line {
                from: self.at,
                to: self.toward,
            },
        }
    }
}

pub(super) struct HookAndBar<'a> {
    hook: Anchor<'a>,
    bar: Anchor<'a>,
}

impl HookAndBar<'_> {
    pub(super) fn to_value(&self) -> Value {
        object([("hook", self.hook.to_value()), ("bar", self.bar.to_value())])
    }

    pub(super) fn pdf(&self, name: &str) -> PdfHookAndBar {
        PdfHookAndBar {
            name: name.to_owned(),
            hook: self.hook.pdf(),
            bar: self.bar.pdf(),
        }
    }
}

fn hook_and_bar<'a>(
    name: &'a str,
    drawing: &'a Pattern,
    fields: &'a BTreeMap<String, Value>,
    lengths: &Lengths,
    occupied: &mut BTreeSet<(&'a str, Point)>,
) -> Result<Placement<'a>, String> {
    if fields.len() != 4 {
        return Err("a hook and bar has name, kind, hook and bar".to_owned());
    }
    let hook = anchor(drawing, fields, lengths, "hook")?;
    let bar = anchor(drawing, fields, lengths, "bar")?;
    for anchor in [&hook, &bar] {
        if !occupied.insert((anchor.piece, anchor.at)) {
            return Err(format!(
                "fastener anchors on {} must be distinct",
                anchor.piece
            ));
        }
    }
    Ok(Placement {
        name,
        kind: Kind::HookAndBar,
        pieces: [hook.piece, bar.piece],
        geometry: Geometry::HookAndBar(HookAndBar { hook, bar }),
    })
}

fn anchor<'a>(
    drawing: &'a Pattern,
    fields: &BTreeMap<String, Value>,
    lengths: &Lengths,
    role: &str,
) -> Result<Anchor<'a>, String> {
    let fields = fields
        .get(role)
        .and_then(Value::as_object)
        .ok_or_else(|| format!("the {role} needs its attachment point and direction"))?;
    if fields.len() != 3 {
        return Err(format!("the {role} has piece, at and toward"));
    }
    let piece_name = required_text(fields, "piece")?;
    let piece = drawing
        .pieces
        .iter()
        .find(|piece| piece.name == piece_name)
        .ok_or_else(|| format!("the {role} names no drawn piece {piece_name}"))?;
    let at = |key| {
        let value = fields
            .get(key)
            .ok_or_else(|| format!("the {role} needs {key}"))?;
        point(lengths, value).map_err(|error| format!("the {role} {key}: {error}"))
    };
    let origin = at("at")?;
    let toward = at("toward")?;
    if !inside(&piece.sew, origin) || along(&piece.sew, origin).is_some() {
        return Err(format!(
            "the {role} anchor must be inside {}'s sew boundary",
            piece.name
        ));
    }
    if origin == toward {
        return Err(format!("the {role} direction needs two different points"));
    }
    Ok(Anchor {
        piece: &piece.name,
        at: origin,
        toward,
    })
}
