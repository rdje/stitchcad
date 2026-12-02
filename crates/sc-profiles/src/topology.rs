use crate::{decimal_text, GeometryRejection};
use sc_artifacts::Pattern;
use sc_constraints::{Rational, Solution, Value};
use sc_geometry::{first_polyline_crossing, Curve, Outline, Point};
use std::cmp::Ordering;

const CUTTING_WIDTH: &str = "max_cutting_width_mm";

/// Checks the source curve chain of a candidate piece.
///
/// Endpoints must meet exactly, including where the chain closes. The recipe supplies
/// the fields that affected the boundary in this candidate.
///
/// # Errors
/// Rejects an empty or disconnected chain or a zero-length straight edge.
pub fn check_curve_continuity(
    piece: &str,
    curves: &[Curve],
    profile_fields: &[String],
) -> Result<(), GeometryRejection> {
    Outline::validate_curve_chain(curves).map_err(|error| GeometryRejection {
        fields: profile_fields.to_vec(),
        message: format!("{piece} has an invalid source boundary. {error}."),
    })
}

/// Checks the final cut boundary of a candidate piece for intersections.
///
/// Pass the cut vertices without a repeated closing vertex and the profile fields
/// that affected that cut boundary.
///
/// # Errors
/// Rejects the first crossing, overlap, or touch between non-neighbouring segments.
pub fn check_cut_intersections(
    piece: &str,
    cut: &[Point],
    profile_fields: &[String],
) -> Result<(), GeometryRejection> {
    if let Some(crossing) = first_polyline_crossing(cut) {
        return Err(GeometryRejection {
            fields: profile_fields.to_vec(),
            message: format!(
                "{piece} has a self-intersecting cut boundary at segments {} and {}.",
                crossing.first, crossing.second
            ),
        });
    }
    Ok(())
}

/// Checks a drawn candidate against the maximum cutting width selected by its Factory Profile.
///
/// The width of each cut boundary includes allowances and follows the piece's grain direction.
/// A profile without a cutting-width selection supplies no limit for this check.
///
/// # Errors
/// Returns a field-linked rejection for the first piece that cannot be measured or exceeds the limit.
pub fn check_cutting_width(
    solution: &Solution,
    pattern: &Pattern,
) -> Result<(), GeometryRejection> {
    let Some(selection) = solution
        .selections
        .iter()
        .find(|selection| selection.name == CUTTING_WIDTH)
    else {
        return Ok(());
    };
    let reject = |message| GeometryRejection {
        fields: vec![selection.field.clone()],
        message,
    };
    let Value::Number(limit) = selection.value else {
        return Err(reject(
            "The maximum cutting width must be a length.".to_owned(),
        ));
    };
    for piece in &pattern.pieces {
        let width_um = piece.across_grain_width().ok_or_else(|| {
            reject(format!(
                "{} needs both a cut boundary and a directed grainline to check its cutting width.",
                piece.name
            ))
        })?;
        let comparison_error = || {
            reject(format!(
                "The cutting width of {} could not be compared exactly.",
                piece.name
            ))
        };
        let width_mm = Rational::new(width_um, 1_000).ok_or_else(comparison_error)?;
        let ordering = width_mm.checked_cmp(limit).ok_or_else(comparison_error)?;
        if ordering == Ordering::Greater {
            let width = decimal_text(width_mm).unwrap_or_else(|| width_mm.to_string());
            let limit = decimal_text(limit).unwrap_or_else(|| limit.to_string());
            return Err(reject(format!(
                "{} spans {width} mm across its grain. The maximum cutting width is {limit} mm.",
                piece.name
            )));
        }
    }
    Ok(())
}
