//! Construction intents reference canonical content; actual geometry and registry checks follow.
use crate::ontology::{EdgeAnchor, EntityId, NotchDefinition, NotchProfileBindings, SeamSideId};

/// Split a canonical sewing correspondence at explicit source-frame anchors on both named sides.
/// The original span supplies physical copies, ranges, direction, ease and stops. This intent does
/// not allocate result identities or assume that equal parameters imply sewing correspondence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitSeamSpan {
    span: EntityId,
    side_a: EdgeAnchor,
    side_b: EdgeAnchor,
}

impl SplitSeamSpan {
    /// Retain both explicit cuts without changing either original edge/parameter frame.
    /// Current span/copy ownership, strict interior cuts, paired correspondence and ease/stop/lineage
    /// preservation require actual registry and geometric validation before execution can mutate.
    #[must_use]
    pub const fn new(span: EntityId, side_a: EdgeAnchor, side_b: EdgeAnchor) -> Self {
        Self {
            span,
            side_a,
            side_b,
        }
    }

    /// Canonical sewing correspondence to resolve; this is not a drafting-edge split target.
    #[must_use]
    pub const fn span(self) -> EntityId {
        self.span
    }

    /// Exact anchor for the named canonical side, without direction/reflection remapping.
    #[must_use]
    pub const fn cut(self, side: SeamSideId) -> EdgeAnchor {
        match side {
            SeamSideId::A => self.side_a,
            SeamSideId::B => self.side_b,
        }
    }
}

/// Request closure of the named canonical dart, using its held operation, intake and references.
/// No caller-copied geometry or resolved intake substitutes for that canonical content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloseDart {
    dart: EntityId,
}

impl CloseDart {
    pub(crate) fn semantic_dart(&self) -> &EntityId {
        let Self { dart } = self;
        dart
    }
    pub(crate) fn geometry_input_guard(&self) {
        let Self { dart } = self;
        let _: &EntityId = dart;
    }

    /// Preserve the actual requested dart identity; registry/currentness checks belong to execution.
    #[must_use]
    pub const fn new(dart: EntityId) -> Self {
        Self { dart }
    }

    /// Canonical dart target whose closing operation the bus must resolve and validate.
    #[must_use]
    pub const fn dart(self) -> EntityId {
        self.dart
    }
}

/// Replace how the garment's pieces are drawn. The core holds this text and does not read it: the drafting layer does, so that an edit has a revision, an actor and an undo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeDrafting {
    document: String,
    authored_draft_pieces: Option<Vec<crate::ontology::AuthoredDraftPiece>>,
    structure: Option<Box<crate::design::DesignStructure>>,
    materials: Option<Box<DraftMaterialReplacement>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DraftMaterialReplacement {
    pub(crate) inventory: crate::ontology::MaterialInventory,
    pub(crate) count: usize,
}

impl ChangeDrafting {
    /// The whole new document, as the drafting layer writes it.
    #[must_use]
    pub const fn new(document: String) -> Self {
        Self {
            document,
            authored_draft_pieces: None,
            structure: None,
            materials: None,
        }
    }

    /// Pair an authored draft document with its typed piece rows in source order.
    #[must_use]
    pub const fn with_draft_pieces(
        document: String,
        pieces: Vec<crate::ontology::AuthoredDraftPiece>,
    ) -> Self {
        Self {
            document,
            authored_draft_pieces: Some(pieces),
            structure: None,
            materials: None,
        }
    }

    /// Submit a complete structural replacement prepared for the current Design and revision.
    /// Existing canonical declarations, material catalog and sewing sources remain authoritative.
    #[must_use]
    pub fn with_structure(
        document: String,
        pieces: Vec<crate::ontology::AuthoredDraftPiece>,
        structure: crate::design::DesignStructure,
    ) -> Self {
        Self {
            document,
            authored_draft_pieces: Some(pieces),
            structure: Some(Box::new(structure)),
            materials: None,
        }
    }

    /// Submit the complete catalog and canonical inputs with the source-owned material suffix.
    /// For each drafted material, append its outstanding width and four flag declarations
    /// in material order. Core checks that every declaration outside this scope is preserved.
    #[must_use]
    pub fn with_materials(
        document: String,
        pieces: Vec<crate::ontology::AuthoredDraftPiece>,
        structure: crate::design::DesignStructure,
        inventory: crate::ontology::MaterialInventory,
        draft_material_count: usize,
    ) -> Self {
        Self {
            document,
            authored_draft_pieces: Some(pieces),
            structure: Some(Box::new(structure)),
            materials: Some(Box::new(DraftMaterialReplacement {
                inventory,
                count: draft_material_count,
            })),
        }
    }

    pub(crate) fn materials(&self) -> Option<&DraftMaterialReplacement> {
        self.materials.as_deref()
    }

    /// The document this installs.
    #[must_use]
    pub fn document(&self) -> &str {
        &self.document
    }

    /// The rows held by this draft replacement, when provided by the drafting host.
    #[must_use]
    pub fn authored_draft_pieces(&self) -> Option<&[crate::ontology::AuthoredDraftPiece]> {
        self.authored_draft_pieces.as_deref()
    }

    /// Exact submitted structural candidate, when present.
    #[must_use]
    pub fn structure(&self) -> Option<&crate::design::DesignStructure> {
        self.structure.as_deref()
    }
}

/// Fields for a new semantic notch, without a client-supplied identity for the new entity.
/// Anchor ownership/currentness and profile bindings are checked against actual records later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddNotch {
    piece: EntityId,
    anchor: EdgeAnchor,
    representation: NotchProfileBindings,
}

impl AddNotch {
    pub(crate) fn semantic_fields(&self) -> (&EntityId, &NotchProfileBindings) {
        let Self {
            piece,
            anchor,
            representation,
        } = self;
        let _: &EdgeAnchor = anchor;
        (piece, representation)
    }
    pub(crate) fn geometry_anchor(&self) -> &EdgeAnchor {
        let Self {
            piece,
            anchor,
            representation,
        } = self;
        let _: &EntityId = piece;
        let _: &NotchProfileBindings = representation;
        anchor
    }

    /// Preserve canonical anchor and symbolic sample/production/profile bindings without defaults.
    #[must_use]
    pub const fn new(
        piece: EntityId,
        anchor: EdgeAnchor,
        representation: NotchProfileBindings,
    ) -> Self {
        Self {
            piece,
            anchor,
            representation,
        }
    }

    /// Requested owning piece; this getter supplies no registry proof.
    #[must_use]
    pub const fn piece(self) -> EntityId {
        self.piece
    }

    /// Exact persistent edge and parameter, never a tessellation position.
    #[must_use]
    pub const fn anchor(self) -> EdgeAnchor {
        self.anchor
    }

    /// Original symbolic representation bindings, including both sample and production.
    #[must_use]
    pub const fn representation(self) -> NotchProfileBindings {
        self.representation
    }

    /// Compose the actual canonical input with an explicitly supplied new identity.
    /// The executing bus supplies a fresh allocated id; this helper allocates nothing and does
    /// not validate uniqueness, ownership, a current anchor, profile truth or release readiness.
    #[must_use]
    pub const fn definition_with_id(self, identity: EntityId) -> NotchDefinition {
        NotchDefinition {
            id: identity,
            anchor: self.anchor,
            representation: self.representation,
        }
    }
}
