#![doc = include_str!("../../../docs/book/src/spec/canonical-artifacts.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod canonical;
mod closures;
mod compare;
mod dxf;
mod graded_dxf;
mod hpgl;
mod judge;
mod notch;

#[doc = include_str!("../../../docs/book/src/spec/mutation-tests.md")]
mod mutation_tests_examples {}
#[doc = include_str!("../../../docs/book/src/spec/dxf-output.md")]
mod dxf_examples {}
#[doc = include_str!("../../../docs/book/src/spec/notch-types.md")]
mod notch_examples {}
mod pattern;
mod pdf;
mod seams;
#[doc = include_str!("../../../docs/book/src/spec/pdf-output.md")]
mod pdf_examples {}

pub use canonical::{
    from_canonical_text, notch_profile_bindings_value, read_notch_profile_bindings,
    to_canonical_text, CanonicalError,
};

/// Version of the crate providing the canonical pattern codec.
pub const CANONICAL_PATTERN_VERSION: &str = env!("CARGO_PKG_VERSION");
pub use closures::{along, closure_reports, ClosureReport};
pub use compare::{compare, Comparison, Difference};
pub use dxf::{
    write_dxf, write_dxf_draft, write_dxf_draft_with_logical_notches, DxfAllowancePolicy,
    DxfArtifact, DxfDraftNotices, DxfError, DxfNotchPolicy, DxfShrinkagePolicy, Flattening,
    LineSemantics, TARGET, WRITER,
};
pub use graded_dxf::{
    write_all_contours, write_base_plus_rules, write_embedded_rules, GradedArtifact, GradingMode,
    NestPiece, NotchEncoding, Paired, RulePoint,
};
pub use hpgl::{
    write_hpgl_boundaries, write_hpgl_draft, write_hpgl_draft_with_cut_labels,
    write_hpgl_draft_with_logical_notches, write_hpgl_draft_with_notch_geometry,
    write_hpgl_draft_with_notices, write_hpgl_outline, write_hpgl_paths, write_hpgl_review,
    HpglArtifact, HpglBoundarySettings, HpglDraftNotice, HpglDraftSettings, HpglError,
    HpglPathSettings, HpglReviewSettings, HPGL_TARGET, HPGL_WRITER,
};
pub use judge::{
    judge_dxf, judge_inputs, judge_pattern, judge_pdf_square, Expectations, Finding,
    PieceExpectation, Span, SpanSide,
};
pub use notch::NotchGeometry;
pub use pattern::{
    AttachmentMethod, ButtonPair, Closure, ClosureKind, DrawnPiece, Fit, GradePoint, Line, Mark,
    MarkKind, Pattern, Pocket, Repair, Seam, SeamSide, Text,
};
pub use pdf::{
    write_pdf, write_pdf_preview, write_pdf_preview_with_logical_notches,
    write_pdf_with_construction, write_pdf_with_folds, PageLayout, PdfArtifact, PdfConstruction,
    PdfError, PdfFastenerAnchor, PdfHookAndBar, PdfPreviewContour, PdfPreviewOptions, PdfZipper,
    PdfZipperSide, Sheet, PDF_TARGET, PDF_WRITER, SCALE_SQUARE,
};
pub use seams::{stretch, stretch_length, walk, WalkError, WalkReport, WALK_TOLERANCE};
