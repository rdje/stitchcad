//! The garment ontology — every first-class object in a StitchCAD design, and the identity that ties them
//! together.
//!
//! Normative source: `docs/book/src/spec/ontology.md` (gate G0, specified by `G0-CONTRACT.3`). Implemented
//! across three ordered slices: **`.3a`** the identity layer, **`.3b`** the persistent-identity contract
//! that resolves references under split/merge/reverse/delete (both landed), and **`.3c`** the
//! geometry-bearing object types (all four structural families landed: pieces, sewing,
//! marks/allowances and garment construction intent). Geometry, recipe execution, profiles and
//! Design/release validation remain their named later gates.
//!
//! The identity layer is the foundation the other two consume: a reference is meaningless without a stable
//! id to point at, and the contract is meaningless without a reference to resolve. It is dependency-free and
//! builds for `wasm32-unknown-unknown`, like the rest of `sc-core`'s core.
//!
//! | Submodule | Contents | Leaf |
//! | --- | --- | --- |
//! | [`allowance`] | per-edge width origins, corner intent and symbolic profile inclusion | `.3c.3c` |
//! | [`anchor`] | shared born-valid semantic anchor checks and typed refusals | `.3c.3a`/`.3c.2b.2` |
//! | [`closure`] | closure instances, canonical buttonhole source, current targets and explicit fly refusal | `.3c.4c.1b` |
//! | [`closure_inventory`] | owned Closure/instance identities and complete current placements | `.6.4.5.2.c` |
//! | [`construction_inventory`] | ordered distinct Dart/fold/Gather/grain/allowance ownership | `.6.4.5.4.d.1` |
//! | [`cut`] | explicit physical-copy identities, complete quantity/orientation validation | `.3c.2b.1` |
//! | [`dart`] | owned apex/legs, intake provenance and closing-operation intent, deferred conservation | `.3c.4a.1` |
//! | [`fold`] | distinct tuck/pleat intent, owned fold references and deferred conservation | `.3c.4a.2a` |
//! | [`gather`] | physical span-side binding and borrowed canonical intake/allocation | `.3c.4a.2b` |
//! | [`grain`] | directed grainline and independent stripe/plaid references, deferred angles | `.3c.3b` |
//! | [`hem`] | finish edge, depth/fold intent and stable current Facing links | `.3c.4b.2` |
//! | [`hem_inventory`] | owned Hems and complete current layer/finish/Facing targets | `.6.4.5.3.c.3` |
//! | [`layer`] | served layer/recipe/material intent; explicit lining execution-scope refusal | `.3c.4b.1` |
//! | [`layer_inventory`] | owned layer families, complete current sources and separate lining scope | `.6.4.5.3.c.1` |
//! | [`material`] | immutable metadata, current typed properties and unapplied shrinkage intent | `.6.4.2.d.3.2` |
//! | [`material_inventory`] | current Material collection and actual Piece assignment targets/reasons | `.6.4.2.d.3.3` |
//! | [`notion`] | physical-copy placements, owned anchors/orientation and current target validation | `.3c.4c.1a` |
//! | [`notion_inventory`] | owned placements and complete current copies/original sources | `.6.4.5.2.b` |
//! | [`seam_notch_context`] | actual local/original-notch context and admitted exact quantities | `.6.5.3.2.3.2.4.3.4.2` |
//! | [`notch`] | immutable semantic anchors and symbolic profile bindings, deferred physical validation | `.3c.3a` |
//! | [`piece_inventory`] | immutable authored Piece collection; reciprocal opposite-hand/equal-quantity pair checks | `.6.4.1` |
//! | [`piece`] | immutable structurally validated `Piece`, complete label view, deferred geometry | `.3c.1` |
//! | [`id`] | `EntityId` (a ULID) and the injected `IdGenerator` | `.3a` |
//! | [`pocket`] | physical placement/composition, symbolic opening and current source checks | `.3c.4d.1` |
//! | [`pocket_inventory`] | owned Pocket collection and every current component interval | `.6.4.5.1.b` |
//! | [`package_identity`] | opaque exact algorithm/digest claims, deferred canonicalizer validation | `.6.2.2.c.2.5.4` |
//! | [`profile_pin`] | exact selected profile/schema/content labels, with deferred G4 validation | `.6.2.2.c.2.1` |
//! | [`seam_ease_amount`] | original-source uniform cumulative amounts and directed portion checks | `.6.5.3.2.3.2.3.3` |
//! | [`seam_ease_workspace`] | explicit borrowed weighted-source workspace admission | `.6.5.3.2.3.2.4.2.2` |
//! | [`seam_ease`] | retained original ease sources and shared source-interval portions | `.6.5.3.2.3.2.3.1` |
//! | [`seam_span_history`] | bounded ordered span births/splits and explicit retired-parent evidence | `.6.5.3.2.3.4.1` |
//! | [`range`] | whole-interval coverage and visible range repairs, distinct from endpoint queries | `.3c.2a` |
//! | [`rational`] | the bounded exact rational a parameter is stored in | `.3a` |
//! | [`mod@reference`] | `EdgeRef`, `PointRef`, `LocalTag` and the `[0, 1]` `Param` | `.3a` |
//! | [`sewing`] | copy-addressed spans, disjoint self-seams, declared ease and semantic stops | `.3c.2b.2` |
//! | [`topology`] | the persistent-identity contract: the edit journal, resolution, `RepairTask`s | `.3b` |

pub mod allowance;
pub mod anchor;
pub mod closure;
pub mod closure_inventory;
pub mod construction_inventory;
pub mod cut;
pub mod dart;
pub mod fold;
pub mod gather;
pub mod grain;
pub mod hem;
pub mod hem_inventory;
pub mod id;
pub mod layer;
pub mod layer_inventory;
pub mod material;
pub mod material_inventory;
pub mod notch;
pub mod notion;
pub mod notion_inventory;
pub mod package_identity;
pub mod piece;
pub mod piece_inventory;
pub mod pocket;
pub mod pocket_inventory;
pub mod profile_pin;
pub mod range;
pub mod rational;
pub mod reference;
pub mod seam_ease;
pub mod seam_ease_amount;
pub mod seam_ease_workspace;
pub mod seam_notch_context;
pub mod seam_span_history;
pub mod sewing;
pub mod topology;

pub use id::{DeterministicIdGenerator, EntityId, IdError, IdGenerator, MAX_TIMESTAMP_MS};
pub use rational::Rational;
pub use reference::{EdgeRef, LocalTag, Param, ParamError, PointRef};
pub use topology::{
    Direction, IdentityLedger, JournalEntry, LedgerError, OffsetFragment, OffsetInterval,
    OpenRepair, OriginalCoordinate, OriginalPointAdmission, OriginalPointAdmissionError,
    OriginalPointCandidate, OriginalPointLimits, OriginalPointProjection,
    OriginalPointProjectionError, OriginalPointProjectionIssue, OrphaningEdit,
    PointJournalAdmissionIssue, PointJournalCollection, Registration, ReleaseReadiness, RepairTask,
    Resolution, ResolvedRef, SplitFragments, SplitSide, TopologyEdit, UniquePointLimits,
    UniquePointOutcome, UniquePointResolution, MAX_EDGES_PER_OPERATION,
};

pub use piece::{
    CuttingSide, DirectedEdge, GeometricValidation, Handedness, LabelField, LabelText,
    LoopLocation, MaterialAssignment, Mirroring, Piece, PieceDefinition, PieceError, PrintedLabel,
};

pub use piece_inventory::{
    AuthoredCutInstructions, AuthoredCutMirroring, AuthoredDeclaration, AuthoredDraftPiece,
    PieceInventory, PieceInventoryError,
};

pub use material::{
    Material, MaterialDefinition, MaterialError, MaterialProperty, MaterialPropertyDeclaration,
    MaterialShrinkage, MaterialShrinkageStage, MaterialTextField,
};

pub use material_inventory::{MaterialInventory, MaterialInventoryError, PieceMaterialView};

pub use range::{
    EdgeRange, RangeCoverage, RangeCoverageError, RangeCoverageIssue, RangeCoverageLimits,
    RangeError, RangeIssue, RangePortion, RangeProgressError, RangeRepairTask, RangeResolution,
    RangeSplitError, ResolvedRange,
};

pub use notch::{
    EdgeAnchor, Notch, NotchDefinition, NotchDimensionBindings, NotchEncoding, NotchError,
    NotchProfileBindings, NotchStyle, ProfileBindingValidation, ProfileParameterRef,
};

pub use cut::{CopyOrientation, CutCopy, CutCopyDefinition, CutPlan, CutPlanError};

pub use anchor::AnchorError;

pub use seam_ease::{
    SeamEase, SeamEaseBindingIssue, SeamEasePortion, SeamEasePortionError, SeamEaseSource,
};
pub use seam_ease_amount::SeamEaseAmountError;
pub use seam_ease_workspace::{
    WeightedEaseAdmission, WeightedEaseAmountError, WeightedEaseLimits, WeightedEaseWorkspaceError,
};
pub use seam_notch_context::{
    NotchContextLimits, NotchEaseAdmission, NotchEaseAmountError, NotchEaseLimits,
    NotchEaseWorkspaceError, NotchSourceAdmission, NotchSourceAdmissionError,
    NotchSourceAdmissionIssue, NotchSourceCollection, NotchSourceRange, NotchSourceValidation,
    NotchSourceValidationError, NotchSourceValidationIssue, OriginalNotchContext,
    OriginalNotchContextError, OriginalNotchContextIssue,
};
pub use seam_span_history::{
    SeamSpanHistory, SeamSpanHistoryEntry, SeamSpanHistoryError, SeamSpanHistoryLimits,
    SeamSpanHistoryState,
};
pub use sewing::{
    DeclaredEase, EaseAmount, EaseDistribution, EaseValidation, SeamDirection, SeamSide,
    SeamSideId, SeamSpan, SeamSpanDefinition, SeamSpanHistoryBindingError, SewingError,
    SewingGraph, SewingGraphDefinition, SewingLandmark, SewingSpanLookup, StopLandmark, TurnPoint,
    WeightIssue, WeightedEaseRegion,
};

pub use grain::{
    DirectedRange, DirectedRangePortion, DirectedRangeResolution, GrainAlignment, GrainAngle,
    GrainReferenceRole, Grainline, GrainlineDefinition, GrainlineError,
};

pub use allowance::{
    AllowanceInclusion, AllowanceWidth, CornerTreatment, SeamAllowance, SeamAllowanceDefinition,
    SeamAllowanceError,
};

pub use dart::{
    Dart, DartDefinition, DartError, DartReferenceRole, IntakeAmount, IntakeValidation,
};

pub use fold::{FoldDefinition, FoldError, FoldReferenceRole, Pleat, Tuck};

pub use gather::{Gather, GatherDefinition, GatherError, GatherIntakeSource, GatherReferenceRole};

pub use layer::{
    Facing, Interfacing, LayerDefinition, LayerEnvelopeError, LayerError, LayerKind,
    LayerOffsetRelationship, Lining,
};

pub use hem::{Hem, HemDefinition, HemDepth, HemError, HemFoldType, HemMethod};
pub use hem_inventory::{HemInventory, HemInventoryError};
pub use layer_inventory::{
    LayerInventory, LayerInventoryError, LayerInventoryPosition, LayerMaterialView, LayerRef,
};

pub use notion::{NotionPlacement, NotionPlacementDefinition, NotionPlacementError};
pub use notion_inventory::{NotionPlacementInventory, NotionPlacementInventoryError};

pub use closure::{
    ButtonholeDerivation, ButtonholeLengthSource, ButtonholeValidation, Closure, ClosureDefinition,
    ClosureEnvelopeError, ClosureError, ClosureInstance, ClosureKind, ClosureLength,
    ClosurePlacementRole, NotionSize,
};
pub use closure_inventory::{ClosureInventory, ClosureInventoryError, ClosureInventoryPosition};
pub use construction_inventory::{
    ConstructionInventory, ConstructionInventoryError, ConstructionInventoryPosition,
    ConstructionKind, ConstructionRef,
};

pub use pocket::{
    Pocket, PocketDefinition, PocketError, PocketOpening, PocketOpeningValidation, PocketPieceRef,
};
pub use pocket_inventory::{PocketInventory, PocketInventoryError};

pub use package_identity::{PackageIdentity, PackageIdentityError};

pub use profile_pin::{
    SelectedProfilePin, SelectedProfilePinDefinition, SelectedProfilePinError,
    SelectedProfilePinField,
};
