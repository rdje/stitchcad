use sc_artifacts::{DrawnPiece, Flattening, Line, MarkKind, Pattern};
use sc_constraints::Rational;
use sc_geometry::{first_polyline_crossing, Point};
use sc_profiles::Refusal;

pub(super) const FIELD: &str = "shrinkage_xy_pct";
const VALUE_PATH: &str = "parameters[shrinkage_xy_pct].value";

/// Converts treated dimensions to cut dimensions in the named drawing's X and Y axes.
#[derive(Clone, Copy)]
pub(crate) struct Shrinkage {
    x: AxisScale,
    y: AxisScale,
}

#[derive(Clone, Copy, PartialEq, Eq)]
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

    fn ceil(self, magnitude: i64) -> Option<i64> {
        let scaled = i128::from(magnitude).checked_mul(self.numerator)?;
        let remainder = scaled % self.denominator;
        i64::try_from(scaled / self.denominator + i128::from(remainder != 0)).ok()
    }

    fn floor(self, magnitude: i64) -> Option<i64> {
        let scaled = i128::from(magnitude).checked_mul(self.numerator)?;
        i64::try_from(scaled / self.denominator).ok()
    }

    fn inverse(self) -> Self {
        Self {
            numerator: self.denominator,
            denominator: self.numerator,
        }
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

    pub(super) fn point(self, at: Point) -> Option<Point> {
        Point::new(self.x.rounded(at.x())?, self.y.rounded(at.y())?).ok()
    }

    pub(super) fn line(self, line: Line) -> Option<Line> {
        Some(Line {
            from: self.point(line.from)?,
            to: self.point(line.to)?,
        })
    }

    pub(super) fn radius_bounds(self, radius_um: i64) -> Option<(i64, i64)> {
        if self.x == self.y {
            let radius = self.x.rounded(radius_um)?;
            return Some((radius, radius));
        }
        // A diagonal scale changes the radius by the cube of the tangent stretch
        // divided by the product of the axis scales. The tangent stretch stays
        // between the two axis scales, giving bounds min²/max and max²/min.
        let lower_step = |value| Some(self.x.floor(value)?.min(self.y.floor(value)?));
        let upper_step = |value| Some(self.x.ceil(value)?.max(self.y.ceil(value)?));
        let low = lower_step(lower_step(radius_um)?)?;
        let high = upper_step(upper_step(radius_um)?)?;
        let low = self
            .x
            .inverse()
            .floor(low)?
            .min(self.y.inverse().floor(low)?);
        let high = self
            .x
            .inverse()
            .ceil(high)?
            .max(self.y.inverse().ceil(high)?);
        Some((low, high))
    }

    pub(super) fn drawing(
        self,
        drawing: &Pattern,
        mut flattening: Flattening,
        include_cut: bool,
        include_cut_notch: impl Fn(MarkKind) -> bool,
    ) -> Result<(Pattern, Flattening), Refusal> {
        let achieved = || {
            if !(0..=flattening.bound).contains(&flattening.achieved) {
                return None;
            }
            let x = self.x.ceil(flattening.achieved)?;
            let y = self.y.ceil(flattening.achieved)?;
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
            self.piece(piece, include_cut, &include_cut_notch)?;
        }
        Ok((compensated, flattening))
    }

    fn piece(
        self,
        piece: &mut DrawnPiece,
        include_cut: bool,
        include_cut_notch: &impl Fn(MarkKind) -> bool,
    ) -> Result<(), Refusal> {
        let outside_range = || {
            refuse(&format!(
                "{} exceeds the compensated drawing range.",
                piece.name
            ))
        };
        let point = |at: Point| self.point(at).ok_or_else(outside_range);
        let line = |item: &mut Line| {
            *item = self.line(*item).ok_or_else(outside_range)?;
            Ok(())
        };
        for (boundary, role) in [(&mut piece.cut, "cut"), (&mut piece.sew, "sew")] {
            if role == "cut" && !include_cut {
                continue;
            }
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
            if mark.kind.is_cut_notch() && !(include_cut && include_cut_notch(mark.kind)) {
                continue;
            }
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
