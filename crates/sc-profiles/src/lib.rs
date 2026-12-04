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
    authorize_profile_share, authorize_profile_share_handoff, check_succession, compose_parameter,
    date_is_valid, notch_dimension_um, preview_profile_share, verify_profile_share_packet,
    CandidateOutcome, CandidateStop, ClaimScope, ComposedParameter, CompositionConflict,
    CompositionError, ContentVersion, Effect, EvidenceBadge, EvidenceLedger, EvidenceRecord,
    GeometryRejection, Layer, LayerDeclaration, NotchArtifactField, NotchArtifactScope,
    NotchBindingFields, NotchContext, NotchSpec, ObservationResult, ParamValue, Parameter, Profile,
    ProfileResolution, ProfileShareAuthority, ProfileSharePreview, ProfileShareRole,
    ProfileShareSigner, ProfileSolveError, Refusal, Resolve, RevocationRecord, Stage, State,
    TargetSystem, EVIDENCE_LEDGER_PATH, MAX_PROFILE_SHARE_PACKET_BYTES, SCHEMA_VERSION,
};
pub use topology::{
    check_curve_continuity, check_cut_intersections, check_cutting_width, check_knife_radius,
    check_offset_knife_radius, check_sew_cutting_width, check_transformed_offset_knife_radius,
};
