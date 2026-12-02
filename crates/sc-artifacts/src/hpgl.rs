//! Absolute, fixed-scale HPGL/2 plot paths.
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

/// A plot file with its canonical settings record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HpglArtifact {
    /// The command stream for a receiver already in HPGL/2 mode.
    pub text: String,
    /// Canonical settings, quantization and qualifications for the file.
    pub record: String,
}

/// Why an outline could not be plotted as supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HpglError {
    /// The boundary collapses, crosses or touches itself at plotter resolution.
    InvalidOutline,
    /// A frame dimension exceeds the range of the plotter coordinates.
    CoordinateRange,
}

impl fmt::Display for HpglError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOutline => formatter
                .write_str("the outline needs a simple closed boundary at plotter resolution"),
            Self::CoordinateRange => {
                formatter.write_str("the outline exceeds the HPGL plotter coordinate range")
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
    let low_x = outline
        .iter()
        .map(|point| point.x())
        .min()
        .ok_or(HpglError::InvalidOutline)?;
    let low_y = outline
        .iter()
        .map(|point| point.y())
        .min()
        .ok_or(HpglError::InvalidOutline)?;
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
        points.push([x, y]);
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
    let width = points
        .iter()
        .map(|[x, _]| *x)
        .max()
        .ok_or(HpglError::InvalidOutline)?;
    let height = points
        .iter()
        .map(|[_, y]| *y)
        .max()
        .ok_or(HpglError::InvalidOutline)?;
    let mut text = format!("IN;IP0,0,{width},{height};SC0,1,0,1,2;PA;SP{cut_pen};");
    append_closed_path(&mut text, &points)?;
    text.push_str("SP0;\n");

    let record = Value::Object(BTreeMap::from([
        ("target".to_owned(), Value::Text(HPGL_TARGET.to_owned())),
        ("writer".to_owned(), Value::Text(HPGL_WRITER.to_owned())),
        ("approval".to_owned(), Value::Text("unapproved".to_owned())),
        ("cut_pen".to_owned(), Value::Int(i64::from(cut_pen.get()))),
        ("plotter_unit_um".to_owned(), Value::Int(PLOTTER_UNIT_UM)),
        ("quantization_achieved_um".to_owned(), Value::Int(achieved)),
        (
            "source_origin_um".to_owned(),
            Value::List(vec![Value::Int(low_x), Value::Int(low_y)]),
        ),
        (
            "frame_plotter_units".to_owned(),
            Value::List(vec![Value::Int(width), Value::Int(height)]),
        ),
    ]))
    .to_text();
    Ok(HpglArtifact { text, record })
}
