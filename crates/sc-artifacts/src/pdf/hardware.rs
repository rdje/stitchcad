//! Prepare and draw the hook and bar as sewing symbols at their checked anchors.
use super::{
    caption_touches, caption_width, draw_line, label, square, PdfError, PdfFastenerAnchor,
};
use crate::{DrawnPiece, Line};
use sc_geometry::Point;
use sc_units::pure;

const ANCHOR_HALF_SIZE: i64 = 650;
const LABEL_SIZE: u32 = 8;

pub(super) struct HookBarMark {
    anchor: Point,
    arrow: [Line; 3],
    label_at: Point,
    role: &'static str,
    bounds: (i64, i64, i64, i64),
}

impl HookBarMark {
    pub(super) fn check(
        name: &str,
        piece: &DrawnPiece,
        anchor: &PdfFastenerAnchor,
        role: &'static str,
        marks: &[Self],
    ) -> Result<Self, PdfError> {
        let invalid = |reason| PdfError::InvalidHookAndBar {
            name: name.to_owned(),
            reason,
        };
        let mark = Self::new(anchor.direction, role)
            .ok_or_else(|| invalid("a printable attachment needs a nonzero direction in range"))?;
        if caption_touches(&piece.cut, mark.bounds) {
            return Err(invalid("the attachment symbol must clear the cut outline"));
        }
        if marks.iter().any(|other| other.touches(mark.bounds)) {
            return Err(invalid(
                "the attachment symbols need separate space on the piece",
            ));
        }
        Ok(mark)
    }

    pub(super) fn touches(&self, area: (i64, i64, i64, i64)) -> bool {
        let (left, bottom, right, top) = area;
        let (x0, y0, x1, y1) = self.bounds;
        left <= x1 && right >= x0 && bottom <= y1 && top >= y0
    }

    pub(super) fn overlaps_strokes(&self, strokes: &[Line]) -> bool {
        strokes
            .iter()
            .any(|line| caption_touches(&[line.from, line.to], self.bounds))
    }

    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    fn new(direction: Line, role: &'static str) -> Option<Self> {
        let anchor = direction.from;
        let dx = (direction.to.x() - anchor.x()) as f64;
        let dy = (direction.to.y() - anchor.y()) as f64;
        let extent = pure::hypot(dx, dy);
        if extent == 0.0 {
            return None;
        }
        let (ux, uy) = (dx / extent, dy / extent);
        let at = |along: f64, across: f64| {
            Point::new(
                anchor.x() + (along * ux - across * uy).round() as i64,
                anchor.y() + (along * uy + across * ux).round() as i64,
            )
            .ok()
        };
        let tip = at(4_000.0, 0.0)?;
        let arrow = [
            Line {
                from: anchor,
                to: tip,
            },
            Line {
                from: tip,
                to: at(2_800.0, 800.0)?,
            },
            Line {
                from: tip,
                to: at(2_800.0, -800.0)?,
            },
        ];
        let label_width = caption_width(role);
        let label_x = if dx > 0.0 {
            anchor.x() - 1_000 - label_width
        } else {
            anchor.x() + 1_000
        };
        let label_at = Point::new(label_x, anchor.y() - 1_000).ok()?;
        let mut bounds = (
            (anchor.x() - ANCHOR_HALF_SIZE).min(label_x),
            label_at.y() - 500,
            (anchor.x() + ANCHOR_HALF_SIZE).max(label_x + label_width),
            label_at.y() + 3_000,
        );
        for line in &arrow {
            for point in [line.from, line.to] {
                bounds.0 = bounds.0.min(point.x());
                bounds.1 = bounds.1.min(point.y());
                bounds.2 = bounds.2.max(point.x());
                bounds.3 = bounds.3.max(point.y());
            }
        }
        let margin = 150;
        let bounds = (
            bounds.0 - margin,
            bounds.1 - margin,
            bounds.2 + margin,
            bounds.3 + margin,
        );
        Some(Self {
            anchor,
            arrow,
            label_at,
            role,
            bounds,
        })
    }

    pub(super) fn draw(&self, out: &mut String, dx: i64, dy: i64) {
        out.push_str("q\n0.1 0.32 0.6 RG\n0.1 0.32 0.6 rg\n0.6 w\n");
        square(
            out,
            self.anchor.x() + dx - ANCHOR_HALF_SIZE,
            self.anchor.y() + dy - ANCHOR_HALF_SIZE,
            2 * ANCHOR_HALF_SIZE,
        );
        for line in self.arrow {
            draw_line(out, line, dx, dy);
        }
        label(
            out,
            self.label_at.x() + dx,
            self.label_at.y() + dy,
            LABEL_SIZE,
            self.role,
        );
        out.push_str("Q\n");
    }
}
