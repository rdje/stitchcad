#![doc = include_str!("../../../docs/book/src/spec/geometry.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod cubic_radius;
mod curve;
#[doc = include_str!("../../../docs/book/src/spec/offsets.md")]
mod offset_examples {}
mod offset;
mod outline;
mod predicate;

pub use curve::{rounded_square_root, Curve, CurveKindError, DEFAULT_TOLERANCE};
pub use offset::{first_polyline_crossing, Allowance, Corner, Offset, OffsetError, MITER_LIMIT};
pub use outline::{Crossing, Outline, OutlineError, Winding};
pub use predicate::{
    orientation, segment_crossing, segment_stays_inside, Fraction, Orientation, Point, PointError,
    SegmentCrossing, MAX_COORDINATE,
};
