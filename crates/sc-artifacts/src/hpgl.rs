//! Absolute, fixed-scale HPGL/2 plot paths.
use sc_geometry::{first_polyline_crossing, Point};
use sc_store::Value;
use sc_units::{round::div_round_half_away_from_zero, Unit};
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::num::NonZeroU8;

mod drawing;
mod labels;

pub use drawing::{
    write_hpgl_boundaries, write_hpgl_draft, write_hpgl_draft_with_cut_labels,
    write_hpgl_draft_with_logical_notches, write_hpgl_draft_with_notch_geometry,
    write_hpgl_draft_with_notices, write_hpgl_paths, write_hpgl_review, HpglBoundarySettings,
    HpglDraftSettings, HpglPathSettings, HpglReviewSettings,
};

/// The registered HPGL/PLT target.
pub const HPGL_TARGET: &str = "plt";
/// The writer identity used in plot records.
pub const HPGL_WRITER: &str = "stitchcad-hpgl-1";

const PLOTTER_UNIT_UM: i64 = Unit::HpglPlotterUnit.ratio_to_micrometres().0;
const MAX_PLOTTER_COORDINATE: i64 = (1 << 30) - 1;
const POINTS_PER_COMMAND: usize = 32;
/// A plot file with its canonical settings record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HpglArtifact {
    /// The command stream for a receiver already in HPGL/2 mode.
    pub text: String,
    /// Canonical settings, quantization and qualifications for the file.
    pub record: String,
}

/// A qualification to plot beside each piece and retain in the companion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HpglDraftNotice {
    /// The used plotter pen assignments follow a preference.
    PreferredPenMap,
    /// At least one selected scalar profile value rests on an assumption.
    AssumedProfileValues,
    /// The scalar candidate applied or overrode a profile preference.
    ProfilePreferences,
    /// The cut contours and their notches are open and omitted.
    OpenCutContours,
    /// The cut contours remain and their open notch strokes are omitted.
    OpenNotches,
    /// The plotted notch geometry rests on an assumption.
    AssumedNotchGeometry,
    /// The plotted notch geometry follows a preference.
    PreferredNotchGeometry,
    /// The cut pen plots the net contour for allowance to be added downstream.
    DownstreamAllowance,
    /// The plotted allowance mode rests on an assumption.
    AssumedAllowance,
    /// The plotted allowance mode follows the selected preference.
    PreferredAllowance,
    /// The profile still needs a material observation. The plot is uncompensated.
    UncompensatedShrinkage,
    /// The applied material compensation rests on an assumption.
    AssumedShrinkage,
    /// The applied material compensation is a preference.
    PreferredShrinkage,
}

impl HpglDraftNotice {
    fn label(self) -> &'static str {
        match self {
            Self::PreferredPenMap => "PREFERRED PEN MAP",
            Self::AssumedProfileValues => "ASSUMED PROFILE VALUES",
            Self::ProfilePreferences => "PROFILE PREFERENCES",
            Self::OpenCutContours => "CUT CONTOUR OPEN",
            Self::OpenNotches => "UNRESOLVED NOTCHES OMITTED",
            Self::AssumedNotchGeometry => "ASSUMED NOTCH GEOMETRY",
            Self::PreferredNotchGeometry => "PREFERRED NOTCH GEOMETRY",
            Self::DownstreamAllowance => "ALLOWANCE ADDED DOWNSTREAM",
            Self::AssumedAllowance => "ASSUMED ALLOWANCE POLICY",
            Self::PreferredAllowance => "PREFERRED ALLOWANCE POLICY",
            Self::UncompensatedShrinkage => "UNCOMPENSATED MATERIAL",
            Self::AssumedShrinkage => "ASSUMED SHRINKAGE",
            Self::PreferredShrinkage => "PREFERRED SHRINKAGE",
        }
    }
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
    /// A mark uses a pen without a declared assignment.
    MissingPen(&'static str),
    /// A piece's line or mark cannot be represented.
    InvalidStroke {
        /// The piece with the invalid line.
        piece: String,
        /// Its annotation role.
        role: &'static str,
    },
    /// A piece's source notch or projected notch shape is invalid.
    InvalidNotch {
        /// The piece with the notch.
        piece: String,
        /// What prevents writing the notch.
        reason: &'static str,
    },
    /// The piece has label text outside the writer's printable ASCII range.
    LabelEncoding(String),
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
            Self::MissingPen(role) => write!(formatter, "choose a pen for {role} marks"),
            Self::InvalidStroke { piece, role } => write!(
                formatter,
                "piece {piece} has a {role} stroke that cannot be plotted at this resolution"
            ),
            Self::InvalidNotch { piece, reason } => write!(formatter, "piece {piece}: {reason}"),
            Self::LabelEncoding(piece) => write!(
                formatter,
                "piece {piece} has a label outside the printable ASCII range"
            ),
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
    origin: [i64; 2],
    placement: [i64; 2],
) -> Result<(Vec<[i64; 2]>, i64), HpglError> {
    let mut points = Vec::with_capacity(outline.len());
    let mut achieved = 0;
    for point in outline {
        let (placed, error) = project_point(*point, origin, placement)?;
        achieved = achieved.max(error);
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

fn project_point(
    point: Point,
    [low_x, low_y]: [i64; 2],
    [placed_x, placed_y]: [i64; 2],
) -> Result<([i64; 2], i64), HpglError> {
    let dx = point.x() - low_x;
    let dy = point.y() - low_y;
    let x = quantize(dx)?;
    let y = quantize(dy)?;
    let placed = [x + placed_x, y + placed_y];
    if placed
        .into_iter()
        .any(|coordinate| coordinate > MAX_PLOTTER_COORDINATE)
    {
        return Err(HpglError::CoordinateRange);
    }
    let error = (dx - x * PLOTTER_UNIT_UM)
        .abs()
        .max((dy - y * PLOTTER_UNIT_UM).abs());
    Ok((placed, error))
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
