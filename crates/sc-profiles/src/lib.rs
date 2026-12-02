#![doc = include_str!("../../../docs/book/src/spec/factory-profiles.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod exact;
mod registry;
mod schema;
mod topology;

pub use exact::{decimal_text, parse_decimal};
pub use registry::{Kind, ParameterSpec, ACCEPTS, NOTCH_CODES, PARAMETERS, PEN_FUNCTIONS};
pub use schema::{
    check_succession, CandidateOutcome, CandidateStop, ClaimScope, ContentVersion, Effect,
    EvidenceRecord, GeometryRejection, Layer, NotchSpec, ObservationResult, ParamValue, Parameter,
    Profile, ProfileResolution, ProfileSolveError, Refusal, Resolve, Stage, State, TargetSystem,
    SCHEMA_VERSION,
};
pub use topology::{
    check_curve_continuity, check_cut_intersections, check_cutting_width, check_knife_radius,
    check_offset_knife_radius,
};
