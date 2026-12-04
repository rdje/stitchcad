#![doc = include_str!("../../../docs/book/src/spec/command-line.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod artifact_profile;
mod design;
mod draft;
mod family;

#[doc = include_str!("../../../docs/book/src/spec/closures.md")]
mod closures_examples {}

#[doc = include_str!("../../../docs/book/src/spec/walking-and-truing.md")]
mod walking_examples {}

#[doc = include_str!("../../../docs/book/src/spec/stable-references.md")]
mod references_examples {}

#[doc = include_str!("../../../docs/book/src/spec/reference-bodice.md")]
mod bodice_examples {}

#[doc = include_str!("../../../docs/book/src/spec/reference-trousers.md")]
mod trousers_examples {}

#[doc = include_str!("../../../docs/book/src/spec/grading.md")]
mod grading_examples {}
mod outline;
pub mod profile_setup;
mod release_manifest;
mod session;

pub use artifact_profile::{DxfFieldDecision, DxfFieldResolution, DxfProfileInputs};
pub use family::{extreme_size_preview, grade_rule_preview, regeneration_preview};
pub use release_manifest::piece_material_preview;
pub use sc_core::command::CommandAuthority;
pub use session::{
    replay, saved_session_opening, Caller, Failure, PreparedProfileDraft, Running, STEPS,
};
