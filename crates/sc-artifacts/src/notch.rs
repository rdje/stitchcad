use crate::{Line, Mark, MarkKind};
use sc_core::ontology::NotchProfileBindings;
use sc_geometry::{Point, MAX_COORDINATE};
use sc_units::pure;
use std::collections::BTreeMap;

pub(crate) const OPEN_PROFILE_NOTCH: &str =
    "Prepare the logical notch with the selected profile before drawing it.";

/// How a draft represents the geometry of its cut-boundary notches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotchGeometry {
    /// Keep the strokes supplied by the drawing.
    Authored,
    /// Omit strokes whose geometry remains open.
    Open,
    /// Draw a slit from each authored anchor along its authored direction.
    Slit {
        /// Profile depth in whole micrometres.
        depth_um: i64,
    },
    /// Two strokes from a transverse mouth to the inward tip.
    V {
        /// Profile depth in whole micrometres.
        depth_um: i64,
        /// Profile width in whole micrometres.
        width_um: i64,
    },
}

pub(crate) fn notch_strokes(
    mark: &Mark,
    geometry: NotchGeometry,
) -> Result<[Option<Line>; 2], &'static str> {
    if matches!(mark.kind, MarkKind::ProfileNotch(_)) {
        return Err(OPEN_PROFILE_NOTCH);
    }
    draw_strokes(mark, geometry)
}

pub(crate) fn profile_notch_strokes(
    mark: &Mark,
    bindings: NotchProfileBindings,
    prepared: Option<&BTreeMap<NotchProfileBindings, NotchGeometry>>,
) -> Result<[Option<Line>; 2], &'static str> {
    let geometry = prepared
        .and_then(|settings| settings.get(&bindings))
        .filter(|&&geometry| geometry != NotchGeometry::Authored)
        .ok_or(OPEN_PROFILE_NOTCH)?;
    draw_strokes(mark, *geometry)
}

#[allow(clippy::cast_precision_loss)]
fn draw_strokes(mark: &Mark, geometry: NotchGeometry) -> Result<[Option<Line>; 2], &'static str> {
    let dimension = |amount: i64| {
        (1..=MAX_COORDINATE)
            .contains(&amount)
            .then_some(amount as f64)
            .ok_or("A notch dimension is outside the supported micrometre range.")
    };
    let stroke = |from, to| Some(Line { from, to });
    match geometry {
        NotchGeometry::Open => Ok([None, None]),
        NotchGeometry::Authored => Ok([stroke(mark.at, mark.toward), None]),
        NotchGeometry::Slit { depth_um } => {
            let frame = NotchFrame::new(mark)?;
            let tip = frame.point(dimension(depth_um)?, 0.0)?;
            Ok([stroke(mark.at, tip), None])
        }
        NotchGeometry::V { depth_um, width_um } => {
            let frame = NotchFrame::new(mark)?;
            let half_width = dimension(width_um)? * 0.5;
            let left = frame.point(0.0, -half_width)?;
            let right = frame.point(0.0, half_width)?;
            let tip = frame.point(dimension(depth_um)?, 0.0)?;
            if left == right || left == tip || right == tip {
                return Err("The V endpoints coincide at whole-micrometre resolution.");
            }
            Ok([stroke(left, tip), stroke(right, tip)])
        }
    }
}

struct NotchFrame {
    anchor: Point,
    inward_x: f64,
    inward_y: f64,
}

impl NotchFrame {
    #[allow(clippy::cast_precision_loss)]
    fn new(mark: &Mark) -> Result<Self, &'static str> {
        let dx = (mark.toward.x() - mark.at.x()) as f64;
        let dy = (mark.toward.y() - mark.at.y()) as f64;
        let distance = pure::hypot(dx, dy);
        if distance == 0.0 {
            return Err("The authored mark has no direction.");
        }
        Ok(Self {
            anchor: mark.at,
            inward_x: dx / distance,
            inward_y: dy / distance,
        })
    }

    #[allow(clippy::cast_possible_truncation)]
    fn point(&self, inward: f64, transverse: f64) -> Result<Point, &'static str> {
        let offset_x = (self.inward_x * inward - self.inward_y * transverse).round() as i64;
        let offset_y = (self.inward_y * inward + self.inward_x * transverse).round() as i64;
        Point::new(self.anchor.x() + offset_x, self.anchor.y() + offset_y)
            .map_err(|_| "A notch endpoint is outside the drawing range.")
    }
}
