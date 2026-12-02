use sc_artifacts::{DrawnPiece, Flattening, Line, Pattern};
use sc_constraints::Rational;
use sc_geometry::{first_polyline_crossing, Point};
use sc_profiles::Refusal;

pub(super) const FIELD: &str = "shrinkage_xy_pct";
const VALUE_PATH: &str = "parameters[shrinkage_xy_pct].value";

/// Converts treated dimensions to cut dimensions in the named drawing's X and Y axes.
#[derive(Clone, Copy)]
pub(super) struct Shrinkage {
    x: AxisScale,
    y: AxisScale,
}

#[derive(Clone, Copy)]
struct AxisScale {
    numerator: i128,
    denominator: i128,
}

impl AxisScale {
    fn new(percent: Rational, axis: usize) -> Result<Self, Refusal> {
        let overflow = || refuse("The shrinkage percentage exceeds the supported exact range.");
        let numerator = percent
            .denominator()
            .checked_mul(100)
            .ok_or_else(overflow)?;
        let denominator = numerator
            .checked_sub(percent.numerator())
            .ok_or_else(overflow)?;
        if denominator <= 0 {
            return Err(Refusal {
                code: "profile_shrinkage_percent_invalid",
                field: format!("{VALUE_PATH}[{axis}]"),
                message: "record a shrinkage percentage below 100".to_owned(),
            });
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    fn rounded(self, coordinate: i64) -> Option<i64> {
        let scaled = i128::from(coordinate).checked_mul(self.numerator)?;
        let remainder = (scaled % self.denominator).abs();
        let nearest = scaled / self.denominator
            + if remainder >= self.denominator - remainder {
                scaled.signum()
            } else {
                0
            };
        i64::try_from(nearest).ok()
    }

    fn deviation_bound(self, deviation: i64) -> Option<i64> {
        let scaled = i128::from(deviation).checked_mul(self.numerator)?;
        let remainder = scaled % self.denominator;
        i64::try_from(scaled / self.denominator + i128::from(remainder != 0)).ok()
    }

    fn rounds_vertices(self) -> bool {
        self.numerator % self.denominator != 0
    }

    fn is_identity(self) -> bool {
        self.numerator == self.denominator
    }
}

impl Shrinkage {
    pub(super) fn new(x: Rational, y: Rational) -> Result<Self, Refusal> {
        Ok(Self {
            x: AxisScale::new(x, 0)?,
            y: AxisScale::new(y, 1)?,
        })
    }

    pub(super) fn is_identity(self) -> bool {
        self.x.is_identity() && self.y.is_identity()
    }

    pub(super) fn drawing(
        self,
        drawing: &Pattern,
        mut flattening: Flattening,
    ) -> Result<(Pattern, Flattening), Refusal> {
        let achieved = || {
            if !(0..=flattening.bound).contains(&flattening.achieved) {
                return None;
            }
            let x = self.x.deviation_bound(flattening.achieved)?;
            let y = self.y.deviation_bound(flattening.achieved)?;
            // Scaling and vertex rounding both contribute to the maximum deviation.
            let rounding = i64::from(self.x.rounds_vertices() || self.y.rounds_vertices());
            x.max(y).checked_add(rounding)
        };
        flattening.achieved = achieved()
            .filter(|value| *value <= flattening.bound)
            .ok_or_else(|| {
                refuse("The compensated drawing would exceed the target's flattening tolerance.")
            })?;
        let mut compensated = drawing.clone();
        for piece in &mut compensated.pieces {
            self.piece(piece)?;
        }
        Ok((compensated, flattening))
    }

    fn piece(self, piece: &mut DrawnPiece) -> Result<(), Refusal> {
        let outside_range = || {
            refuse(&format!(
                "{} exceeds the compensated drawing range.",
                piece.name
            ))
        };
        let point = |at: Point| {
            let x = self.x.rounded(at.x()).ok_or_else(outside_range)?;
            let y = self.y.rounded(at.y()).ok_or_else(outside_range)?;
            Point::new(x, y).map_err(|_| outside_range())
        };
        let line = |item: &mut Line| {
            item.from = point(item.from)?;
            item.to = point(item.to)?;
            Ok(())
        };
        for (boundary, role) in [(&mut piece.cut, "cut"), (&mut piece.sew, "sew")] {
            for vertex in boundary.iter_mut() {
                *vertex = point(*vertex)?;
            }
            if boundary.len() < 3
                || boundary
                    .as_slice()
                    .windows(2)
                    .any(|pair| pair.first() == pair.last())
                || boundary.first() == boundary.last()
                || first_polyline_crossing(boundary).is_some()
            {
                return Err(refuse(&format!(
                    "{} has an invalid compensated {role} boundary.",
                    piece.name
                )));
            }
        }
        line(&mut piece.grain)?;
        if piece.grain.from == piece.grain.to {
            return Err(refuse(&format!(
                "{} loses its grain direction after compensation.",
                piece.name
            )));
        }
        for item in &mut piece.internal {
            line(item)?;
        }
        for mark in &mut piece.marks {
            mark.at = point(mark.at)?;
            mark.toward = point(mark.toward)?;
        }
        for label in &mut piece.labels {
            label.at = point(label.at)?;
        }
        Ok(())
    }
}

fn refuse(message: &str) -> Refusal {
    Refusal {
        code: "profile_shrinkage_geometry_invalid",
        field: VALUE_PATH.to_owned(),
        message: message.to_owned(),
    }
}
