//! Draw the two sewing marks of a checked button and buttonhole pair.
use super::{caption_touches, draw_line, HookBarMark, PdfError};
use crate::{ButtonPair, DrawnPiece, Line, MarkKind};
use sc_geometry::{segment_crossing, segment_stays_inside, Point, SegmentCrossing};
use sc_units::pure;

const HALF_MARK_UM: i64 = 1_000;

pub(super) enum ButtonMark {
    Centre { at: Point, strokes: [Line; 2] },
    Hole { opening: Line, strokes: [Line; 3] },
}

impl ButtonMark {
    pub(super) fn for_piece(
        piece: &DrawnPiece,
        pairs: &[ButtonPair],
        hooks_and_bars: &[HookBarMark],
    ) -> Result<Vec<Self>, PdfError> {
        let mut marks: Vec<Self> = Vec::new();
        for pair in pairs {
            let invalid = |reason| PdfError::InvalidButton {
                name: pair.name.clone(),
                reason,
            };
            let mut placed = Vec::new();
            if pair.button_piece == piece.name {
                let at = pair.button_at;
                let drills = piece
                    .marks
                    .iter()
                    .filter(|mark| mark.kind == MarkKind::Drill && mark.at == at);
                if drills.count() != 1 {
                    return Err(invalid("the button needs one matching centre mark"));
                }
                placed.push(Self::centre(at));
            }
            if pair.hole_piece == piece.name {
                let opening = Line {
                    from: pair.hole_from,
                    to: pair.hole_to,
                };
                if piece
                    .internal
                    .iter()
                    .filter(|&&line| line == opening)
                    .count()
                    != 1
                {
                    return Err(invalid("the buttonhole needs one matching internal span"));
                }
                placed.push(Self::hole(opening));
            }
            for mark in placed {
                let mark =
                    mark.ok_or_else(|| invalid("the sewing mark needs printable geometry"))?;
                if mark.strokes().iter().any(|line| {
                    !segment_stays_inside(&piece.sew, line.from, line.to)
                        || !segment_stays_inside(&piece.cut, line.from, line.to)
                }) {
                    return Err(invalid(
                        "the sewing marks must clear the sew and cut outlines",
                    ));
                }
                if marks.iter().any(|other| other.crosses(&mark))
                    || hooks_and_bars
                        .iter()
                        .any(|other| other.overlaps_strokes(mark.strokes()))
                {
                    return Err(invalid(
                        "the closure marks need separate space on the piece",
                    ));
                }
                marks.push(mark);
            }
        }
        Ok(marks)
    }

    fn centre(at: Point) -> Option<Self> {
        let corner = |dx, dy| Point::new(at.x() + dx, at.y() + dy).ok();
        let half = HALF_MARK_UM;
        Some(Self::Centre {
            at,
            strokes: [
                Line {
                    from: corner(-half, -half)?,
                    to: corner(half, half)?,
                },
                Line {
                    from: corner(-half, half)?,
                    to: corner(half, -half)?,
                },
            ],
        })
    }

    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    fn hole(opening: Line) -> Option<Self> {
        let dx = (opening.to.x() - opening.from.x()) as f64;
        let dy = (opening.to.y() - opening.from.y()) as f64;
        let length = pure::hypot(dx, dy);
        if length == 0.0 {
            return None;
        }
        let x = (-dy / length * HALF_MARK_UM as f64).round() as i64;
        let y = (dx / length * HALF_MARK_UM as f64).round() as i64;
        let cap = |at: Point| {
            Some(Line {
                from: Point::new(at.x() - x, at.y() - y).ok()?,
                to: Point::new(at.x() + x, at.y() + y).ok()?,
            })
        };
        Some(Self::Hole {
            opening,
            strokes: [opening, cap(opening.from)?, cap(opening.to)?],
        })
    }

    fn strokes(&self) -> &[Line] {
        match self {
            Self::Centre { strokes, .. } => strokes,
            Self::Hole { strokes, .. } => strokes,
        }
    }

    fn crosses(&self, other: &Self) -> bool {
        self.strokes().iter().any(|line| {
            other.strokes().iter().any(|stroke| {
                segment_crossing(line.from, line.to, stroke.from, stroke.to)
                    != SegmentCrossing::Apart
            })
        })
    }

    pub(super) fn touches(&self, area: (i64, i64, i64, i64)) -> bool {
        self.strokes()
            .iter()
            .any(|line| caption_touches(&[line.from, line.to], area))
    }

    pub(super) fn draw(&self, out: &mut String, dx: i64, dy: i64) {
        out.push_str("q\n0 G\n0.6 w\n");
        for line in self.strokes() {
            draw_line(out, *line, dx, dy);
        }
        out.push_str("Q\n");
    }
}
