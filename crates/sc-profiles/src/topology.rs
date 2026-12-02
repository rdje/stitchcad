use crate::{decimal_text, GeometryRejection};
use sc_artifacts::Pattern;
use sc_constraints::{Rational, Solution, Value};
use std::cmp::Ordering;

const CUTTING_WIDTH: &str = "max_cutting_width_mm";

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
