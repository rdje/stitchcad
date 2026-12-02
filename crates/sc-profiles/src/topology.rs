use crate::{decimal_text, GeometryRejection};
use sc_artifacts::{DrawnPiece, Pattern};
use sc_constraints::{Rational, Solution, Value};
use sc_geometry::{first_polyline_crossing, Curve, Offset, Outline, Point};
use std::cmp::Ordering;

const CUTTING_WIDTH: &str = "max_cutting_width_mm";
const KNIFE_RADIUS: &str = "min_knife_radius_mm";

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
    check_width(solution, pattern, DrawnPiece::across_grain_width, "cut")
}

/// Checks the net boundary against the selected cutting width when the receiver adds allowances.
///
/// # Errors
/// Returns a field-linked rejection for the first piece without a measurable net boundary
/// or whose width exceeds the limit.
pub fn check_sew_cutting_width(
    solution: &Solution,
    pattern: &Pattern,
) -> Result<(), GeometryRejection> {
    check_width(solution, pattern, DrawnPiece::across_grain_sew_width, "sew")
}

fn check_width(
    solution: &Solution,
    pattern: &Pattern,
    width_of: fn(&DrawnPiece) -> Option<i64>,
    boundary: &str,
) -> Result<(), GeometryRejection> {
    let Some((limit, field)) = selected_length(solution, CUTTING_WIDTH)? else {
        return Ok(());
    };

    for piece in &pattern.pieces {
        let width_um = width_of(piece).ok_or_else(|| {
            field_rejection(
                field,
                format!(
                    "{} needs both a {boundary} boundary and a directed grainline to check its cutting width.",
                    piece.name
                ),
            )
        })?;
        let (width_mm, ordering) = compare_length(width_um, limit, field, &piece.name)?;
        if ordering == Ordering::Greater {
            return Err(field_rejection(
                field,
                format!(
                    "{} spans {} across its grain. The maximum cutting width is {}.",
                    piece.name,
                    length_label(width_mm),
                    length_label(limit)
                ),
            ));
        }
    }
    Ok(())
}

/// Checks measured bends in the drawn cut boundary against the selected minimum knife radius.
///
/// The measurement uses the same polyline estimate as the grading check, rounded to a
/// micrometre. A profile with no selected limit supplies no radius check.
///
/// # Errors
/// Rejects the first piece whose sampled bend is tighter than the selected radius.
#[allow(clippy::cast_possible_truncation)]
pub fn check_knife_radius(solution: &Solution, pattern: &Pattern) -> Result<(), GeometryRejection> {
    let Some((limit, field)) = selected_length(solution, KNIFE_RADIUS)? else {
        return Ok(());
    };

    for piece in &pattern.pieces {
        let Some(radius_um) = piece.sampled_cut_radius() else {
            continue;
        };
        check_radius(
            radius_um.round() as i64,
            limit,
            field,
            &piece.name,
            "sampled",
        )?;
    }
    Ok(())
}

/// Checks a piece's retained source-curve offset bends against the selected minimum knife radius.
///
/// The radius comes from the source curve and allowance. It remains available for a cut
/// polyline which is too coarse to show the bend between its vertices.
///
/// # Errors
/// Rejects a retained circular or cubic bend tighter than the selected radius.
pub fn check_offset_knife_radius(
    solution: &Solution,
    piece: &str,
    offset: &Offset,
) -> Result<(), GeometryRejection> {
    if let Some((limit, field)) = selected_length(solution, KNIFE_RADIUS)? {
        for (radius_um, kind) in retained_bends(offset) {
            if let Some(radius_um) = radius_um {
                check_radius(radius_um, limit, field, piece, kind)?;
            }
        }
    }
    Ok(())
}

/// Checks the retained offset bends after a transform that changes their radius.
///
/// The caller supplies conservative lower and upper radii in whole micrometres
/// for each retained minimum. An exact rounded result uses the same value for both.
///
/// # Errors
/// Rejects an invalid or unavailable interval, a bend below the selected limit,
/// or an interval that cannot establish that the bend meets the limit.
pub fn check_transformed_offset_knife_radius(
    solution: &Solution,
    piece: &str,
    offset: &Offset,
    radius_bounds: impl Fn(i64) -> Option<(i64, i64)>,
) -> Result<(), GeometryRejection> {
    let Some((limit, field)) = selected_length(solution, KNIFE_RADIUS)? else {
        return Ok(());
    };
    for (radius_um, kind) in retained_bends(offset) {
        let Some(radius_um) = radius_um else {
            continue;
        };
        let (low, high) = radius_bounds(radius_um)
            .filter(|(low, high)| *low >= 0 && low <= high)
            .ok_or_else(|| {
                field_rejection(
                    field,
                    format!("{piece} has no supported transformed radius for its {kind} cut bend."),
                )
            })?;
        if low == high {
            check_radius(low, limit, field, piece, &format!("compensated {kind}"))?;
        } else {
            let (low_mm, low_order) = compare_length(low, limit, field, piece)?;
            if low_order != Ordering::Less {
                continue;
            }
            let (high_mm, high_order) = compare_length(high, limit, field, piece)?;
            let message = if high_order == Ordering::Less {
                format!(
                    "{piece} has a compensated {kind} cut bend of at most {}. The minimum knife radius is {}.",
                    length_label(high_mm),
                    length_label(limit)
                )
            } else {
                format!(
                    "{piece} cannot establish the compensated {kind} cut radius meets {} with bounds from {} to {}.",
                    length_label(limit),
                    length_label(low_mm),
                    length_label(high_mm)
                )
            };
            return Err(field_rejection(field, message));
        }
    }
    Ok(())
}

fn retained_bends(offset: &Offset) -> [(Option<i64>, &'static str); 2] {
    [
        (offset.minimum_circular_radius(), "circular"),
        (offset.minimum_cubic_radius(), "cubic"),
    ]
}

fn check_radius(
    radius_um: i64,
    limit: Rational,
    field: &str,
    piece: &str,
    kind: &str,
) -> Result<(), GeometryRejection> {
    let (radius_mm, ordering) = compare_length(radius_um, limit, field, piece)?;
    if ordering == Ordering::Less {
        return Err(field_rejection(
            field,
            format!(
                "{piece} has a {kind} cut bend of radius {}. The minimum knife radius is {}.",
                length_label(radius_mm),
                length_label(limit)
            ),
        ));
    }
    Ok(())
}

fn selected_length<'a>(
    solution: &'a Solution,
    name: &str,
) -> Result<Option<(Rational, &'a str)>, GeometryRejection> {
    let Some(selection) = solution.selections.iter().find(|value| value.name == name) else {
        return Ok(None);
    };
    match selection.value {
        Value::Number(value) if value.sign() == Ordering::Greater => {
            Ok(Some((value, &selection.field)))
        }
        _ => Err(field_rejection(
            &selection.field,
            "The selected limit must be a positive length.".to_owned(),
        )),
    }
}

fn compare_length(
    measured_um: i64,
    limit_mm: Rational,
    field: &str,
    piece: &str,
) -> Result<(Rational, Ordering), GeometryRejection> {
    let comparison_error = || {
        field_rejection(
            field,
            format!("The measured length of {piece} could not be compared exactly."),
        )
    };
    let measured_mm = Rational::new(measured_um, 1_000).ok_or_else(comparison_error)?;
    let ordering = measured_mm
        .checked_cmp(limit_mm)
        .ok_or_else(comparison_error)?;
    Ok((measured_mm, ordering))
}

fn length_label(value: Rational) -> String {
    let number = decimal_text(value).unwrap_or_else(|| value.to_string());
    format!("{number} mm")
}

fn field_rejection(field: &str, message: String) -> GeometryRejection {
    GeometryRejection {
        fields: vec![field.to_owned()],
        message,
    }
}
