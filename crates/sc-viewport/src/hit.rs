//! Picking and snapping, decided by exact integer comparison so that a near tie cannot go the wrong way.
use crate::{corpus::Piece, Point};
use num_bigint::{BigInt, BigUint, Sign};

/// One edge: the piece, and the edge's position in that piece's closed outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EdgeRef {
    /// The piece's position.
    pub piece: usize,
    /// The edge's position: it runs from this vertex to the next.
    pub edge: usize,
}

/// A selection on an arranged cut outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    /// The full cut outline of the piece at this position in the scene.
    Piece(usize),
    /// The segment from the referenced vertex to the next vertex.
    Edge(EdgeRef),
    /// The vertex at the start of the referenced segment.
    Vertex(EdgeRef),
}

impl Selection {
    /// The selected piece's position in the arranged scene.
    #[must_use]
    pub const fn piece_index(self) -> usize {
        match self {
            Self::Piece(index) => index,
            Self::Edge(at) | Self::Vertex(at) => at.piece,
        }
    }
}

/// The nearest edge to a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Which edge.
    pub edge: EdgeRef,
    minimum_reach: u64,
}

impl Hit {
    /// Whether the point lies within `reach` micrometres of the edge.
    #[must_use]
    pub const fn within(&self, reach: i64) -> bool {
        reach.unsigned_abs() >= self.minimum_reach
    }
}

fn squared_norm(x: &BigInt, y: &BigInt) -> BigUint {
    x.magnitude().pow(2) + y.magnitude().pow(2)
}

// Keeping the squared distance as a fraction preserves exact ordering between edges.
fn squared_distance(p: Point, a: Point, b: Point) -> (BigUint, BigUint) {
    let difference = |end: i64, start: i64| BigInt::from(i128::from(end) - i128::from(start));
    let (dx, dy) = (difference(b.x, a.x), difference(b.y, a.y));
    let (rx, ry) = (difference(p.x, a.x), difference(p.y, a.y));
    let along = &rx * &dx + &ry * &dy;
    if along.sign() != Sign::Plus {
        return (squared_norm(&rx, &ry), BigUint::from(1_u8));
    }
    let length = squared_norm(&dx, &dy);
    if along.magnitude() >= &length {
        return (squared_norm(&(rx - dx), &(ry - dy)), BigUint::from(1_u8));
    }
    let cross = rx * dy - ry * dx;
    (cross.magnitude().pow(2), length)
}

/// The edge nearest a point, across all pieces, with ties going to the earlier piece and edge.
#[must_use]
pub fn nearest_edge(pieces: &[Piece], point: Point) -> Option<Hit> {
    nearest(pieces, point, None)
}

fn nearest(pieces: &[Piece], point: Point, reach: Option<u64>) -> Option<Hit> {
    let mut best: Option<(EdgeRef, BigUint, BigUint)> = None;
    for (piece_at, piece) in pieces.iter().enumerate() {
        let count = piece.outline.len();
        for edge in 0..count {
            let (Some(a), Some(b)) = (
                piece.outline.get(edge),
                piece.outline.get((edge + 1) % count),
            ) else {
                continue;
            };
            // Exclude edges outside the reach box before doing wide arithmetic.
            if reach.is_some_and(|reach| {
                point.x.abs_diff(point.x.clamp(a.x.min(b.x), a.x.max(b.x))) > reach
                    || point.y.abs_diff(point.y.clamp(a.y.min(b.y), a.y.max(b.y))) > reach
            }) {
                continue;
            }
            let (top, bottom) = squared_distance(point, *a, *b);
            let closer = best
                .as_ref()
                .is_none_or(|(_, best_top, best_bottom)| &top * best_bottom < best_top * &bottom);
            if closer {
                best = Some((
                    EdgeRef {
                        piece: piece_at,
                        edge,
                    },
                    top,
                    bottom,
                ));
            }
        }
    }
    best.map(|(edge, top, bottom)| {
        let floor = (&top / &bottom).sqrt();
        let minimum = if floor.pow(2) * bottom < top {
            floor + 1_u8
        } else {
            floor
        };
        Hit {
            edge,
            minimum_reach: u64::try_from(minimum).unwrap_or(u64::MAX),
        }
    })
}

/// The edge under a point, if one lies within `reach` micrometres.
#[must_use]
pub fn pick(pieces: &[Piece], point: Point, reach: i64) -> Option<EdgeRef> {
    nearest(pieces, point, Some(reach.unsigned_abs()))
        .filter(|hit| hit.within(reach))
        .map(|hit| hit.edge)
}

/// The vertex nearest a point, across all pieces, with ties going to the earlier piece and vertex.
#[must_use]
pub fn snap(pieces: &[Piece], point: Point) -> Option<EdgeRef> {
    let mut best: Option<((bool, u128), EdgeRef)> = None;
    for (piece_at, piece) in pieces.iter().enumerate() {
        for (vertex, at) in piece.outline.iter().enumerate() {
            let distance = at.squared_distance(point);
            if best.is_none_or(|(current, _)| distance < current) {
                best = Some((
                    distance,
                    EdgeRef {
                        piece: piece_at,
                        edge: vertex,
                    },
                ));
            }
        }
    }
    best.map(|(_, found)| found)
}

/// The closest vertex when it lies within `reach` micrometres of the point.
#[must_use]
pub fn snap_within(pieces: &[Piece], point: Point, reach: i64) -> Option<EdgeRef> {
    let found = snap(pieces, point)?;
    let at = *pieces.get(found.piece)?.outline.get(found.edge)?;
    let (carry, squared) = at.squared_distance(point);
    let reach = u128::from(reach.unsigned_abs());
    (!carry && squared <= reach * reach).then_some(found)
}
