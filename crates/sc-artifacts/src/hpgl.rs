//! Absolute, fixed-scale HPGL/2 plot paths.
use crate::canonical::from_lowest;
use crate::{DrawnPiece, Flattening, Pattern};
use sc_geometry::{first_polyline_crossing, Point};
use sc_store::Value;
use sc_units::{round::div_round_half_away_from_zero, Unit};
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::num::NonZeroU8;

/// The registered HPGL/PLT target.
pub const HPGL_TARGET: &str = "plt";
/// The writer identity used in plot records.
pub const HPGL_WRITER: &str = "stitchcad-hpgl-1";

const PLOTTER_UNIT_UM: i64 = Unit::HpglPlotterUnit.ratio_to_micrometres().0;
const MAX_PLOTTER_COORDINATE: i64 = (1 << 30) - 1;
const POINTS_PER_COMMAND: usize = 32;
const PIECE_GAP: i64 = 5_000 / PLOTTER_UNIT_UM;

/// Roll width and pens for the two boundary roles in a plotter draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HpglBoundarySettings {
    /// Available roll width, in whole micrometres.
    pub roll_width_um: i64,
    /// The pen carrying the cut boundaries.
    pub cut: NonZeroU8,
    /// The pen carrying the sew boundaries.
    pub draw: NonZeroU8,
}

/// A plot file with its canonical settings record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HpglArtifact {
    /// The command stream for a receiver already in HPGL/2 mode.
    pub text: String,
    /// Canonical settings, quantization and qualifications for the file.
    pub record: String,
}

/// Why an outline or drawing could not be plotted as supplied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HpglError {
    /// The boundary collapses, crosses or touches itself at plotter resolution.
    InvalidOutline,
    /// A frame dimension exceeds the range of the plotter coordinates.
    CoordinateRange,
    /// The supplied roll width cannot form a positive representable frame.
    InvalidRollWidth,
    /// The pieces do not form a named single-size drawing.
    InvalidDrawing,
    /// The drawing has a duplicated piece identity.
    DuplicatePiece(String),
    /// A piece's boundary exceeds the usable roll width.
    PieceTooWide(String),
    /// A piece has an invalid cut or sew boundary.
    InvalidBoundary {
        /// The piece with the invalid ring.
        piece: String,
        /// The role of the ring.
        boundary: &'static str,
    },
    /// The source polyline is outside its stated flattening bound.
    TessellationBound,
}

impl fmt::Display for HpglError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOutline => formatter
                .write_str("the outline needs a simple closed boundary at plotter resolution"),
            Self::CoordinateRange => {
                formatter.write_str("the outline exceeds the HPGL plotter coordinate range")
            }
            Self::InvalidRollWidth => {
                formatter.write_str("give a positive roll width within the HPGL frame range")
            }
            Self::InvalidDrawing => {
                formatter.write_str("the plot needs at least one piece and only one size")
            }
            Self::DuplicatePiece(piece) => write!(formatter, "the plot repeats piece {piece}"),
            Self::PieceTooWide(piece) => {
                write!(formatter, "piece {piece} is wider than the plotter roll")
            }
            Self::InvalidBoundary { piece, boundary } => write!(
                formatter,
                "piece {piece} needs a simple closed {boundary} boundary at plotter resolution"
            ),
            Self::TessellationBound => {
                formatter.write_str("the outline is outside its stated flattening bound")
            }
        }
    }
}

impl std::error::Error for HpglError {}

fn quantize(distance: i64) -> Result<i64, HpglError> {
    let units = div_round_half_away_from_zero(i128::from(distance), i128::from(PLOTTER_UNIT_UM))
        .map_err(|_| HpglError::CoordinateRange)?;
    if units > MAX_PLOTTER_COORDINATE {
        return Err(HpglError::CoordinateRange);
    }
    Ok(units)
}

fn append_closed_path(out: &mut String, points: &[[i64; 2]]) -> Result<(), HpglError> {
    let Some((first, rest)) = points.split_first() else {
        return Err(HpglError::InvalidOutline);
    };
    let [x, y] = first;
    let _ = write!(out, "PU{x},{y};");
    // Keep each command bounded while retaining one uninterrupted pen-down path.
    for batch in rest.chunks(POINTS_PER_COMMAND) {
        out.push_str("PD");
        for (index, [x, y]) in batch.iter().enumerate() {
            if index != 0 {
                out.push(',');
            }
            let _ = write!(out, "{x},{y}");
        }
        out.push(';');
    }
    let _ = write!(out, "PD{x},{y};PU;");
    Ok(())
}

fn bounds<'a>(
    points: impl IntoIterator<Item = &'a Point>,
) -> Result<([i64; 2], [i64; 2]), HpglError> {
    let mut points = points.into_iter();
    let first = points.next().ok_or(HpglError::InvalidOutline)?;
    let mut low = [first.x(), first.y()];
    let mut high = low;
    for point in points {
        low = [low[0].min(point.x()), low[1].min(point.y())];
        high = [high[0].max(point.x()), high[1].max(point.y())];
    }
    Ok((low, high))
}

fn project_outline(
    outline: &[Point],
    [low_x, low_y]: [i64; 2],
    [placed_x, placed_y]: [i64; 2],
) -> Result<(Vec<[i64; 2]>, i64), HpglError> {
    let mut points = Vec::with_capacity(outline.len());
    let mut achieved = 0;
    for point in outline {
        let dx = point.x() - low_x;
        let dy = point.y() - low_y;
        let x = quantize(dx)?;
        let y = quantize(dy)?;
        achieved = achieved
            .max((dx - x * PLOTTER_UNIT_UM).abs())
            .max((dy - y * PLOTTER_UNIT_UM).abs());
        let placed = [x + placed_x, y + placed_y];
        if placed
            .into_iter()
            .any(|coordinate| coordinate > MAX_PLOTTER_COORDINATE)
        {
            return Err(HpglError::CoordinateRange);
        }
        points.push(placed);
    }
    points.dedup();
    if points.first() == points.last() {
        points.pop();
    }
    let closed = points
        .iter()
        .map(|&[x, y]| Point::new(x * PLOTTER_UNIT_UM, y * PLOTTER_UNIT_UM))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| HpglError::CoordinateRange)?;
    if closed.len() < 3 || first_polyline_crossing(&closed).is_some() {
        return Err(HpglError::InvalidOutline);
    }
    Ok((points, achieved))
}

fn pair([x, y]: [i64; 2]) -> Value {
    Value::List(vec![Value::Int(x), Value::Int(y)])
}

fn frame_record(frame: [i64; 2], achieved: i64) -> BTreeMap<String, Value> {
    BTreeMap::from([
        ("target".to_owned(), Value::Text(HPGL_TARGET.to_owned())),
        ("writer".to_owned(), Value::Text(HPGL_WRITER.to_owned())),
        ("approval".to_owned(), Value::Text("unapproved".to_owned())),
        ("plotter_unit_um".to_owned(), Value::Int(PLOTTER_UNIT_UM)),
        ("quantization_achieved_um".to_owned(), Value::Int(achieved)),
        ("frame_plotter_units".to_owned(), pair(frame)),
    ])
}

fn start_plot([width, height]: [i64; 2], first_pen: NonZeroU8) -> String {
    format!("IN;IP0,0,{width},{height};SC0,1,0,1,2;PA;SP{first_pen};")
}

/// Plot one closed contour, moving its lower bounds to the plotter origin without scaling.
///
/// The boundary may repeat its first sample at the end. Adjacent samples at the same
/// plotter coordinate collapse to one. The record reports the translation and quantization.
///
/// # Errors
/// The quantized outline is invalid or exceeds the supported coordinate range.
pub fn write_hpgl_outline(
    outline: &[Point],
    cut_pen: NonZeroU8,
) -> Result<HpglArtifact, HpglError> {
    let (origin, [high_x, high_y]) = bounds(outline)?;
    let [low_x, low_y] = origin;
    let (points, achieved) = project_outline(outline, origin, [0, 0])?;
    let frame = [quantize(high_x - low_x)?, quantize(high_y - low_y)?];
    let mut text = start_plot(frame, cut_pen);
    append_closed_path(&mut text, &points)?;
    text.push_str("SP0;\n");

    let mut record = frame_record(frame, achieved);
    record.insert("cut_pen".to_owned(), Value::Int(i64::from(cut_pen.get())));
    record.insert("source_origin_um".to_owned(), pair(origin));
    Ok(HpglArtifact {
        text,
        record: Value::Object(record).to_text(),
    })
}

struct PlacedBoundaries {
    cut: Vec<[i64; 2]>,
    sew: Vec<[i64; 2]>,
}

fn project_boundary(
    piece: &DrawnPiece,
    role: &'static str,
    points: &[Point],
    origin: [i64; 2],
    placement: [i64; 2],
) -> Result<(Vec<[i64; 2]>, i64), HpglError> {
    project_outline(&from_lowest(points), origin, placement).map_err(|error| {
        if error == HpglError::InvalidOutline {
            HpglError::InvalidBoundary {
                piece: piece.name.clone(),
                boundary: role,
            }
        } else {
            error
        }
    })
}

/// Lay out the cut and sew boundaries of a single-size drawing on a plotter roll.
///
/// Pieces are placed in name order, without rotation or scaling, with a 5 mm gap between
/// their bounding rectangles. Sew boundaries are plotted before cut boundaries.
///
/// # Errors
/// Refuses an invalid drawing, invalid boundary, unsupported flattening or a piece
/// that does not fit the roll at full scale.
pub fn write_hpgl_boundaries(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglBoundarySettings,
) -> Result<HpglArtifact, HpglError> {
    if flattening.achieved < 0 || flattening.achieved > flattening.bound {
        return Err(HpglError::TessellationBound);
    }
    let roll_width = settings.roll_width_um / PLOTTER_UNIT_UM;
    if !(1..=MAX_PLOTTER_COORDINATE).contains(&roll_width) {
        return Err(HpglError::InvalidRollWidth);
    }
    let size = &pattern
        .pieces
        .first()
        .ok_or(HpglError::InvalidDrawing)?
        .size;
    let mut pieces: Vec<_> = pattern.pieces.iter().collect();
    pieces.sort_by(|left, right| left.name.cmp(&right.name));
    if size.is_empty()
        || pieces
            .iter()
            .any(|piece| &piece.size != size || piece.name.is_empty())
    {
        return Err(HpglError::InvalidDrawing);
    }
    for window in pieces.windows(2) {
        if let [left, right] = window {
            if left.name == right.name {
                return Err(HpglError::DuplicatePiece(left.name.clone()));
            }
        }
    }

    let mut plots = Vec::with_capacity(pieces.len());
    let mut placement_records = Vec::with_capacity(pieces.len());
    let (mut x, mut y, mut row_height) = (0, 0, 0);
    let (mut frame_width, mut frame_height, mut achieved) = (0, 0, 0);
    for piece in pieces {
        let (origin, [high_x, high_y]) = bounds(piece.cut.iter().chain(&piece.sew))?;
        let [low_x, low_y] = origin;
        let width_um = high_x - low_x;
        if width_um > settings.roll_width_um {
            return Err(HpglError::PieceTooWide(piece.name.clone()));
        }
        let width = quantize(width_um)?;
        let height = quantize(high_y - low_y)?;
        if width > roll_width {
            return Err(HpglError::PieceTooWide(piece.name.clone()));
        }
        if x + width > roll_width {
            x = 0;
            y += row_height + PIECE_GAP;
            row_height = 0;
        }
        let placement = [x, y];
        let (cut, cut_error) = project_boundary(piece, "cut", &piece.cut, origin, placement)?;
        let (sew, sew_error) = project_boundary(piece, "sew", &piece.sew, origin, placement)?;
        achieved = achieved.max(cut_error).max(sew_error);
        frame_width = frame_width.max(x + width);
        frame_height = frame_height.max(y + height);
        row_height = row_height.max(height);
        x += width + PIECE_GAP;
        plots.push(PlacedBoundaries { cut, sew });
        placement_records.push(Value::Object(BTreeMap::from([
            ("piece".to_owned(), Value::Text(piece.name.clone())),
            ("source_origin_um".to_owned(), pair(origin)),
            ("placement_plotter_units".to_owned(), pair(placement)),
        ])));
    }

    let frame = [frame_width, frame_height];
    let mut text = start_plot(frame, settings.draw);
    for piece in &plots {
        append_closed_path(&mut text, &piece.sew)?;
    }
    if settings.cut != settings.draw {
        let _ = write!(text, "SP{};", settings.cut);
    }
    for piece in &plots {
        append_closed_path(&mut text, &piece.cut)?;
    }
    text.push_str("SP0;\n");

    let mut record = frame_record(frame, achieved);
    record.extend([
        ("design".to_owned(), Value::Text(pattern.design.clone())),
        (
            "design_revision".to_owned(),
            Value::Text(pattern.revision.clone()),
        ),
        ("size".to_owned(), Value::Text(size.clone())),
        (
            "roll_width_um".to_owned(),
            Value::Int(settings.roll_width_um),
        ),
        (
            "piece_gap_um".to_owned(),
            Value::Int(PIECE_GAP * PLOTTER_UNIT_UM),
        ),
        ("placements".to_owned(), Value::List(placement_records)),
        (
            "tessellation_bound_um".to_owned(),
            Value::Int(flattening.bound),
        ),
        (
            "tessellation_achieved_um".to_owned(),
            Value::Int(flattening.achieved),
        ),
        (
            "pens".to_owned(),
            Value::Object(BTreeMap::from([
                ("cut".to_owned(), Value::Int(i64::from(settings.cut.get()))),
                (
                    "draw".to_owned(),
                    Value::Int(i64::from(settings.draw.get())),
                ),
            ])),
        ),
        (
            "losses".to_owned(),
            Value::List(vec![Value::Text("boundaries_only".to_owned())]),
        ),
    ]);
    Ok(HpglArtifact {
        text,
        record: Value::Object(record).to_text(),
    })
}
