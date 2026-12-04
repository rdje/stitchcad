//! Arrange pieces for inspection while keeping exact micrometre coordinates.

use crate::{EdgeRef, Piece, Point, ViewError};
use sc_artifacts::{Line, Pattern};
use sc_geometry::Point as PatternPoint;

const ROW_WIDTH: i64 = 1_200_000;
const PIECE_GAP: i64 = 20_000;

/// A kind of line with a distinct presentation in the viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// Boundary with seam allowances.
    Cut,
    /// Net sewing boundary.
    Sew,
    /// Grain direction.
    Grain,
    /// Internal construction line.
    Internal,
    /// Notch or drill mark.
    Notch,
}

impl LineKind {
    /// The token used by the development viewer.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Cut => "cut",
            Self::Sew => "sew",
            Self::Grain => "grain",
            Self::Internal => "internal",
            Self::Notch => "notch",
        }
    }
}

/// A line ready to be mapped from micrometres to pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternLine {
    /// The drawing layer.
    pub kind: LineKind,
    /// Vertices in the arranged view, in draw order.
    pub points: Vec<Point>,
}

/// An arranged pattern for inspection. Positive y points down.
#[derive(Clone, Debug, Default)]
pub struct PatternScene {
    /// Names indexed in the same order as the pieces.
    pub names: Vec<String>,
    /// Cut boundaries for picking, in name order.
    pub pieces: Vec<Piece>,
    /// Boundaries and marks, in draw order.
    pub lines: Vec<PatternLine>,
    /// The placement and text of each label.
    pub labels: Vec<(Point, String)>,
    /// The width of the arranged cut boundaries, in micrometres.
    pub width: i64,
    /// The height of the arranged cut boundaries, in micrometres.
    pub height: i64,
}

impl PatternScene {
    /// Finds a drafted piece by its name in this scene.
    #[must_use]
    pub fn piece_index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|piece| piece == name)
    }

    /// Returns the closed cut line of the piece at this position in the scene.
    #[must_use]
    pub fn cut_outline(&self, piece: usize) -> Option<&[Point]> {
        self.lines
            .iter()
            .filter(|line| line.kind == LineKind::Cut)
            .nth(piece)
            .map(|line| line.points.as_slice())
    }

    /// Returns a cut vertex in the arranged view.
    #[must_use]
    pub fn cut_vertex(&self, vertex: EdgeRef) -> Option<Point> {
        self.pieces
            .get(vertex.piece)?
            .outline
            .get(vertex.edge)
            .copied()
    }

    /// Returns the endpoints of a cut edge in the arranged view.
    #[must_use]
    pub fn cut_edge(&self, edge: EdgeRef) -> Option<[Point; 2]> {
        let outline = &self.pieces.get(edge.piece)?.outline;
        let start = *outline.get(edge.edge)?;
        let end = *outline.get((edge.edge + 1) % outline.len())?;
        Some([start, end])
    }

    /// Arrange a draft into rows with a gap between pieces. The draft stays in its own coordinates.
    ///
    /// # Errors
    /// Returns [`ViewError::TooLarge`] if the arranged pattern exceeds the viewport's coordinate range.
    pub fn from_pattern(pattern: &Pattern) -> Result<Self, ViewError> {
        let mut scene = Self::default();
        let (mut x, mut y, mut row_height) = (0_i64, 0_i64, 0_i64);
        let add = |a: i64, b: i64| a.checked_add(b).ok_or(ViewError::TooLarge);
        for piece in pattern.pieces_in_name_order() {
            let Some((low_x, low_y, high_x, high_y)) = extent(&piece.cut) else {
                continue;
            };
            let (width, height) = (high_x - low_x, high_y - low_y);
            if x > 0 && add(x, width)? > ROW_WIDTH {
                y = add(add(y, row_height)?, PIECE_GAP)?;
                x = 0;
                row_height = 0;
            }
            // Each piece keeps its shape. Only the view's y axis turns over.
            let place = |at: PatternPoint| -> Result<Point, ViewError> {
                Ok(Point {
                    x: add(x, at.x() - low_x)?,
                    y: add(y, high_y - at.y())?,
                })
            };
            let polyline = |points: &[PatternPoint]| -> Result<Vec<Point>, ViewError> {
                points.iter().copied().map(place).collect()
            };
            let closed = |mut points: Vec<Point>| {
                if let Some(first) = points.first().copied() {
                    points.push(first);
                }
                points
            };
            let line = |item: &Line| -> Result<Vec<Point>, ViewError> {
                Ok(vec![place(item.from)?, place(item.to)?])
            };
            let mut draw = |kind, points| scene.lines.push(PatternLine { kind, points });
            let outline = polyline(&piece.cut)?;
            draw(LineKind::Cut, closed(outline.clone()));
            draw(LineKind::Sew, closed(polyline(&piece.sew)?));
            draw(LineKind::Grain, line(&piece.grain)?);
            for item in &piece.internal {
                draw(LineKind::Internal, line(item)?);
            }
            for mark in &piece.marks {
                draw(LineKind::Notch, vec![place(mark.at)?, place(mark.toward)?]);
            }
            for label in &piece.labels {
                scene.labels.push((place(label.at)?, label.text.clone()));
            }
            scene.names.push(piece.name.clone());
            scene.pieces.push(Piece {
                outline,
                annotations: Vec::new(),
            });
            scene.width = scene.width.max(add(x, width)?);
            scene.height = scene.height.max(add(y, height)?);
            x = add(add(x, width)?, PIECE_GAP)?;
            row_height = row_height.max(height);
        }
        Ok(scene)
    }
}

fn extent(points: &[PatternPoint]) -> Option<(i64, i64, i64, i64)> {
    let first = points.first()?;
    let (mut low_x, mut low_y, mut high_x, mut high_y) =
        (first.x(), first.y(), first.x(), first.y());
    for at in points.iter().skip(1) {
        low_x = low_x.min(at.x());
        low_y = low_y.min(at.y());
        high_x = high_x.max(at.x());
        high_y = high_y.max(at.y());
    }
    Some((low_x, low_y, high_x, high_y))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::*;
    use sc_artifacts::DrawnPiece;
    use sc_geometry::MAX_COORDINATE;

    #[test]
    fn a_row_layout_that_exceeds_the_coordinate_range_is_refused() {
        let point = |x, y| PatternPoint::new(x, y).expect("valid pattern coordinate");
        let cut = vec![
            point(0, -MAX_COORDINATE),
            point(ROW_WIDTH, -MAX_COORDINATE),
            point(ROW_WIDTH, MAX_COORDINATE),
            point(0, MAX_COORDINATE),
        ];
        let piece = DrawnPiece {
            name: "piece".into(),
            size: "M".into(),
            quantity: 1,
            sew: cut.clone(),
            cut,
            grain: Line {
                from: point(10, -1),
                to: point(10, 1),
            },
            internal: Vec::new(),
            marks: Vec::new(),
            labels: Vec::new(),
            closures: Vec::new(),
            grade_points: Vec::new(),
        };
        let mut pattern = Pattern {
            style: "oversized".into(),
            design: String::new(),
            revision: "0".into(),
            pieces: vec![piece.clone(); 3],
            seams: Vec::new(),
            repairs: Vec::new(),
            fits: Vec::new(),
            pockets: Vec::new(),
            buttons: Vec::new(),
        };
        assert!(PatternScene::from_pattern(&pattern).is_ok());
        pattern.pieces.push(piece);
        assert_eq!(
            PatternScene::from_pattern(&pattern).expect_err("layout exceeds range"),
            ViewError::TooLarge
        );
    }
}
