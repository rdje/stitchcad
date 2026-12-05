# Garment ontology

> **Status:** normative specification, gate **G0** (roadmap §3.1, §4.1). Specified here; implemented by
> `sc-core` and `sc-measure` at gate G1 (leaves `G1-SLICE.3`, `G1-SLICE.4`). Pieces are now structurally
> implemented with whole-interval repair queries (§10); all four structural object families are complete. Terms below are
> defined in the [glossary](glossary.md).

This chapter defines every first-class object in a StitchCAD design: what it is, what it must carry,
what must hold for it to be valid, and how it keeps its identity when the geometry around it changes.

Three principles govern the whole model:

1. **The design is a recipe, not a drawing.** The authoritative content is the measurement table, the
   formula graph and the ordered drafting operations. Contours, meshes and render data are *derived*
   and are never authoritative (§2.2 of the roadmap). Imported geometry that has no history is stored
   explicitly as primitives and is always distinguishable from drafted geometry.
2. **Identity is stable and topological.** Notches, grade points and seam spans reference *entities*
   (edges, points), never array indices or tessellation vertices (§4.1).
3. **Uncertainty is part of the object, not a comment about it.** Every parameter carries a state —
   known fact, unknown fact, selectable choice, overridable preference, or derived value — and unknown
   facts are never assigned a value by the solver.

## 1. Identity

Every semantic entity carries an **entity id**: a ULID, assigned once at creation, never reused, never
re-derived from content. Ids are stable across saves, grades and exports, which is what makes evidence,
approvals and manifests able to name a specific object.

The implemented injected IdGenerator returns Result<EntityId, IdError>. Allocation is fallible:
the deterministic generator issues its final available128-bit identity once, then returns
IdError::Exhausted on every later call. It never wraps to zero or repeats an earlier identity.
An explicit from_start(0) still begins a separate deterministic sequence at zero; new() begins at1.
Production clock/entropy sources remain injected rather than read by domain code.

Each topology journal reserves the identity of every recorded operation.
For example, if a second generator starts at the ID of an earlier edge
declaration, a split from that generator returns `OperationAlreadyRecorded`
and leaves the live edges and registered references intact. The same guard
applies to operations such as reversing an edge and retiring it. The generator
has already supplied a candidate when this refusal occurs. For example, a
deterministic generator that supplied a duplicate ID of 10 next supplies 11.

| Topology error | Meaning |
| --- | --- |
| `OperationAlreadyRecorded` | An operation ID is already reserved by this journal |

Independent source ledgers can be combined in caller order. The combined
journal keeps each source's live edges and registered references. For example,
the draft's net ledger combines the front and back journals and uses the
same back journal for both mirror pieces.

```rust
use sc_core::ontology::{DeterministicIdGenerator, EntityId, IdError, IdGenerator};
let mut ids = DeterministicIdGenerator::from_start(u128::MAX);
assert_eq!(ids.next_id(), Ok(EntityId::from_bits(u128::MAX)));
assert_eq!(ids.next_id(), Err(IdError::Exhausted));
assert_eq!(ids.next_id(), Err(IdError::Exhausted));
```

Declare/split/merge/reverse/delete/offset validate their arguments before allocation. An allocator
refusal returns LedgerError::IdGeneration with the original IdError and its standard error source,
leaving the journal, live-edge set and registrations unchanged. This supports deterministic retry
and preserves valid operation identities; command-level transactions remain a separate layer.
The focused exhaustion target checks terminal boundaries, all six edits with two actual allocator
errors, unchanged complete state and precondition-before-allocation ordering.

Canonical explicit-tag declarations use `IdentityLedger::declare_tagged_edges` with an already
identified operation. Count/duplicate-tag/prior-operation checks precede journal mutation;the
method issues no operation id and preserves existing sources. The
[native output contract](../annexes/drafting-output-contracts.md#native-explicit-tag-edge-declarations)
separates registration from host issuance/global authority and cross-replay role continuity.

Geometric sub-entities are addressed through **stable topological references**, not indices:

- `EdgeRef` — an edge of a piece boundary, of a hole, or of an internal construction line, identified
  by the entity id of the operation that created it plus a local, persistent tag.
- `PointRef` — a constructed point (an intersection, a notch anchor, a grade point), identified the
  same way.

A reference is **parameterized** where the consumer needs a position along an edge: the parameter is a
rational in `[0, 1]` of that edge's own length, so it survives a change of tessellation and a change of
units. It is never a vertex index.

### 1.1 The persistent-identity contract

When an edit changes the topology a reference points into, exactly one of two things happens:

| Edit | Required behaviour |
| --- | --- |
| split an edge | references to the original edge resolve to the fragment that still contains their parameter; references at the split point resolve to both, and the consumer states which it wants |
| merge edges | references survive onto the merged edge with their parameter recomputed by arc length |
| reverse an edge | references survive; parameters become `1 − t`; directed consumers are told |
| delete an edge | every reference to it becomes **unresolved** and produces a repair task |
| fragment by offsetting | references are mapped to the offset fragments where the mapping is unambiguous, otherwise unresolved |

**No silent reassignment.** An unresolved reference is a first-class, visible object — a *repair task*
— that names the reference, the edit that orphaned it, and the candidate resolutions. A design with
unresolved references can be saved and inspected; it cannot be released (§8 of the release contract).

### 1.2 Exact source-frame range partition

The core interval primitive partitions a held range into lower and upper positive-length ranges at
one strict interior cut. Both keep the original edge and its original parameter frame. For a range
from1/7 through6/7, a cut at2/3 is still2/3 of that source edge; it is not renormalized within either child.

| API token | Meaning |
| --- | --- |
| `EdgeRange` | Original edge reference and exact ascending positive-length interval |
| `Param` | Exact rational position within the source edge's unit interval |
| `split_at` | Return lower/upper intervals meeting at a strict interior parameter |
| `RangeSplitError` | Refusal retaining the exact original range and requested cut |
| `range` | Original held interval in the split refusal |
| `at` | Original requested cut in the split refusal |

```rust
use sc_core::ontology::{EdgeRange, EdgeRef, EntityId, LocalTag, Param, Rational};
let edge = EdgeRef::new(EntityId::from_bits(1), LocalTag::FIRST);
let from = Param::new(Rational::new(1, 7)?)?;
let cut = Param::new(Rational::new(2, 3)?)?;
let to = Param::new(Rational::new(6, 7)?)?;
let original = EdgeRange::new(edge, from, to)?;
let [lower, upper] = original.split_at(cut)?;
assert_eq!((lower.from(), lower.to()), (from, cut));
assert_eq!((upper.from(), upper.to()), (cut, to));
let refused = original.split_at(from).expect_err("endpoint");
assert_eq!((refused.range, refused.at), (original, from));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Endpoint and exterior cuts return the original interval and cut as structured evidence. This copies
fixed bounds without arithmetic recomputation, rounding, allocation, identity issuance or a topology
edit. The original range remains available. Children use the ordinary current interval-resolution
queries, including visible repairs for unresolved references and exact mapping after later edits.
The paired sewing handler still owns physical-copy/pairing, direction, ease, stop and lineage obligations.
This interval operation alone supplies no sewing mutation or physical correspondence certificate.

### 1.3 Exact normalized source progress

A held range can report the exact fraction of its source interval at a supplied source-frame
position. Endpoints return zero/one. Exterior positions retain an original bounds refusal; successful
arithmetic checks the complete reduced fraction against the reference rational's signed64-bit fields.

| API token | Meaning |
| --- | --- |
| `relative_progress` | Exact complete normalized fraction for a position within the held closed interval |
| `Rational` | Bounded exact reference fraction;distinct from the formula workspace rational |
| `RangeProgressError` | Original range/position and bounds or numeric refusal |
| `Outside` | Position lies outside the held closed interval,before numerical recomputation |
| `Arithmetic` | Complete reduced fraction exceeds the bounded representation;original UnitError remains its source |

```rust
use sc_core::ontology::{EdgeRange, EdgeRef, EntityId, LocalTag, Param, Rational};
let edge = EdgeRef::new(EntityId::from_bits(1), LocalTag::FIRST);
let from = Param::new(Rational::new(1, 7)?)?;
let to = Param::new(Rational::new(6, 7)?)?;
let at = Param::new(Rational::new(2, 3)?)?;
let range = EdgeRange::new(edge, from, to)?;
assert_eq!(range.relative_progress(at)?, Rational::new(11, 15)?);
assert_eq!(range.relative_progress(from)?, Rational::ZERO);
assert_eq!(range.relative_progress(to)?, Rational::ONE);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The kernel cancels all numerator/denominator factor pairs before multiplication. It does not first
materialize a bounded offset and extent. With source denominators 9223372036854775806,
9223372036854775804 and 9223372036854775802, the offset needs 125 denominator bits, while complete
progress 4611686018427387901/9223372036854775804 fits 63 and is accepted. A complete reduced denominator
of 9223372036854775808 genuinely exceeds the bound and retains its typed arithmetic refusal.

Independent Python Fraction fixtures cover values, endpoints, exterior positions and refusals
when the reduced result exceeds its width. Native tests consume the tracked fixture and preserve the original numeric
source chain. This is source-frame mathematics:unknown topology remains unresolved,and copy,
currentness and physical correspondence still require their actual checks. Error boxing occurs
only on numeric refusal;successful computation uses fixed-width integer arithmetic.

## 2. Measurement and fit

### 2.1 `MeasurementTable`

A named set of scalar measurements. Each entry carries:

- **name** and **machine token** (the token is stable and never rendered raw to a user);
- **value** in internal units, plus the **unit** it was entered in;
- **kind**: `body` (an ISO 8559 / ASTM D5219 style body measurement) or `garment` (a point of measure
  of the garment itself, a POM);
- **landmark** — the anatomical or garment landmarks the measurement runs between, as references, not
  prose;
- **procedure** — how it is taken, as a reference to a documented procedure, not free text;
- **source** and **state** (§5).

A measurement without a landmark or a procedure is **rejected**: an unrepeatable measurement cannot be
evidence for anything, and a factory dispute about "the chest" is a dispute about landmarks.

Body measurements and garment POMs are distinct kinds and are never silently interchanged. The
relationship between them is `Ease`.

### 2.2 `Ease`

Ease is a first-class mapping from a body measurement to the corresponding garment POM, per POM:

- the **body measurement** it derives from;
- the **garment POM** it produces;
- the **ease value** (a length, signed — negative ease is compression and is legal only where declared);
- the **fit intent** it belongs to: `close`, `semi`, `loose` (a named, ordered vocabulary, so a fit
  intent can be compared, filtered and validated against a size chart);
- its **state** and **provenance**.

Ease is what makes measurement-driven regeneration and factory grade rules reconcilable: without it, a
graded size and a re-drafted size differ by an amount nobody can explain.

### 2.3 `SizeSet`

The set of sizes a design is instantiated in: labels, their order, the base size, and the mapping to a
size system (EN 13402, ASTM D5585, alphanumeric, numeric, or custom). Ownership — whether the size set
belongs to the design, the factory profile, or an order object — is decided in the [size-sets chapter](size-sets.md).

## 3. The design

### 3.1 `Design`

A `Design` is the construction recipe plus its semantic content:

- **identity and revision** — an entity id and a monotonically increasing revision counter, which is
  what a command's revision precondition and an approval bind to;
- **parameters** — named values exposed to formulas, each with a state (§5);
- **a `MeasurementTable`** reference and an **`Ease`** set;
- **a `SizeSet`** reference;
- **the formula graph** — an acyclic graph of expressions over measurements, parameters, profile
  parameters and previously constructed points/lengths/angles, in the language the
  [formula language](formula-language.md) chapter specifies;
- **the ordered operation list** — the drafting history, replayable from scratch;
- **the `SewingGraph`**;
- **materials** and their assignment to pieces;
- **imported geometry**, if any, stored as explicit primitives with `origin: imported` and no
  fabricated history.

Evaluation is deterministic and single-pass over the acyclic recipe graph (§6.1 of the roadmap): given
the same inputs, the same design produces the same geometry on every platform, byte for byte after
canonicalization.

### 3.2 Drafting operations

Operations are typed, ordered and replayable. The v1 set covers the supported envelope: construct
points from formulas; draw lines, arcs and Béziers; offset an edge by a seam allowance; slash and
spread; close a dart; add a notch; place a grainline; walk and true a seam; mirror; join pieces at a
seam. Every operation is invoked through the command bus, which is the only mutation path.

Two operations are first-class editing operations rather than validation checks, because a patternmaker
performs them deliberately:

- **`walk`** — traverse a seam correspondence (a sleeve cap around an armscye), reporting the length
  differential per span and planting balance notches at declared positions.
- **`true`** — adjust a seam so that its two sides match within the declared tolerance, attributing any
  remaining differential to declared ease rather than hiding it.

## 4. Geometry-bearing objects

### 4.1 `Piece`

A pattern piece. Required content:

- **outer boundary** — a closed loop of edges, oriented **counter-clockwise** in the piece's own frame;
- **holes** — zero or more closed internal loops (cutouts), each oriented opposite to the boundary;
- **internal construction lines** — non-cutting geometry (fold lines, placement lines, dart legs);
- **multiplicity** — how many of this piece are cut;
- **mirroring** — whether the piece is cut as a pair with one mirrored, or as a single asymmetric piece;
- **cut-on-fold** — whether the boundary includes a fold edge, and which edge it is;
- **face / wrong side** — which side is up when cutting;
- **material** — an assignment, or an explicit unresolved state;
- **layer index** — the ordering used by 3D assembly (see the V1 track);
- **identity and label data** — entity id plus the printed label content: name, size, cut quantity,
  pair L/R, fold indicator, fabric and colorway.

Invariants: the boundary is closed and simple; the winding is CCW; holes lie strictly inside the
boundary and do not intersect each other; a piece marked cut-on-fold has exactly one fold edge; label
data is complete enough to print without consulting anything else.

### 4.2 `SeamSpan` and `SewingGraph`

A `SeamSpan` is an oriented correspondence between two edge ranges:

- the **two sides** — `(physical cut-copy identity, EdgeRef, parameter range)` each; the copy
  names its pattern Piece and orientation through a complete `CutPlan`;
- **direction** — which end of side A meets which end of side B;
- **declared ease distribution** — signed side-A-minus-side-B length, with explicit allocation
  (uniform, weighted to a region, anchored between notches);
- **stop landmarks** — notches or turn points where the sewing stops or changes direction.

Spans may be **partial** (a sub-range of an edge) and **one-to-many** (one edge range sewn to several),
which is how a sleeve cap meets an armscye with a shoulder notch in between.

The `SewingGraph` is the first-class object holding the spans. It lives in the `Design`, not inside the
meshing code: assembly order, walk/true operations and 3D stitching all read it, and a garment whose
sewing graph is an implementation detail of its renderer cannot be validated.

Same-copy seams are legal when the two current ranges have disjoint positive-length interiors;
shared endpoints are legal. Identical/overlapping material intervals on one physical copy are refused.
Two different copies of the same Piece may use the same source interval. See §10 for the structural
implementation and its deferred geometric/ease checks (D35/D57).

Invariant: every span references edges that exist; a differential beyond the declared ease distribution
is a *finding* (reported by `walk`), not a silent stretch.

### 4.3 `Dart`, `Tuck`, `Pleat`, `Gather`

Closures with semantics, not line art. Each carries its **intake** (the length it removes or absorbs),
its **apex** or fold line, its **direction**, and the **operation** that closes it. Slash-and-spread is
a drafting operation on the recipe, not a property of these objects.

Invariant: intake is conserved by the closing operation — closing a dart removes exactly its intake
from the boundary length, within the numerical tolerance class.

### 4.4 `SeamAllowance`

A **derived object attached to an edge**, not a global switch:

- **width** per edge (a length, from a formula, a profile parameter, or an explicit value);
- **corner treatment** — miter, slant, envelope, trim, or step;
- **inclusion policy** — whether the allowance is included in the stored contour or generated
  downstream. This is resolved **per Factory Profile**, because it is exactly the kind of thing two
  cutting rooms disagree about; it is never a project-wide boolean.

The named [DXF draft](dxf-output.md) applies that profile decision at export. A receiver that
generates the allowance gets the sew boundary on its cut layer. The authored edge allowance remains
in the design.

Because allowances are derived by offsetting, they inherit the offset engine's error budget: an
allowance that cannot be produced within the declared bound fails explicitly rather than emitting
self-intersecting geometry.

### 4.5 `Notch`

A semantic matching mark whose physical representation is resolved at export:

- **position** — an `EdgeRef` plus a parameter, so it survives edits to the edge;
- **type** — single, double, V, I, T, U, castle, slit, drill;
- **geometry** — depth and width, with sample-room and production values where they differ;
- **encoding** — whether the target receives a coded point (position + direction + depth + type) or
  drawn geometry.

All of type, geometry and encoding are **Factory Profile parameters**; the ontology stores the
semantics, the profile decides the bytes.

### 4.6 `Grainline`

A **directed** entity: it has a direction, so "grain parallel to centre back" is expressible and
checkable. It supports bias and off-grain by an angle, and supports **dual references** — a stripe or
plaid reference in addition to the garment grain — because a striped fabric constrains placement
independently of the weave direction.

### 4.7 `Hem`, `Facing`, `Lining`, `Interfacing`, `Closure`, `Pocket`

Each is an object with its own parameters rather than a convention about how lines are drawn:

- **Hem** — depth, fold type, the edge it finishes, and whether it is turned or faced.
- **Facing / Lining / Interfacing** — the piece they serve, their offset relationship, and their
  material assignment.
- **Closure** — button/buttonhole pairs and zippers, with placement positions, counts and sizes; a
  buttonhole's length is derived from its button, not entered twice.
- **Pocket** — position, orientation, opening type, and the piece(s) it is composed of.

A construction outside the supported envelope produces an explicit diagnostic (see the feature matrix),
never an approximation.

## 5. Uncertainty states

Every parameter in the model — a measurement, an ease value, an allowance width, a notch depth, a
profile parameter — carries one state:

| State | Meaning | May it be exported? |
| --- | --- | --- |
| `known` | a fact with scoped evidence | yes |
| `assumed` | a value taken on a recorded human assumption | yes, with the assumption in the manifest |
| `unknown` | requires observation; **no value is invented** | governed by the artifact policy matrix |
| `preference` | an overridable default with provenance | yes, marked as a preference |
| `derived` | computed from others; its state follows its inputs | follows its inputs |

An `unknown` is never silently defaulted. Defaults exist only as `preference` values with provenance,
and the artifact policy matrix — not the object — decides what an unresolved unknown blocks.

## 6. Materials

A `Material` carries the properties the product actually uses: name, composition where known, width,
whether it has a nap or a directional print, whether it is striped or checked (which activates the
dual grainline reference), and its shrinkage if measured. Shrinkage is applied as an explicit
transformation at a declared stage of the pipeline, never folded silently into a coordinate.
Executable [Material property inputs](material-inputs.md) retain canonical state and unapplied stage intent.

## 7. Serialization

The canonical project format is a directory of canonical-text files plus attachments, with:

- stable key order and declared float formatting;
- ULID entity ids;
- no wall-clock values in canonical content;
- a schema version and a migration path;
- preservation of unknown extensions — a file written by a newer version is not silently stripped by an
  older reader.

Two saves of the same state are byte-identical. Derived data (tessellations, meshes, caches) is not
part of the canonical project; it is regenerated.

## 8. Verification status of external claims

- **ISO 8559 / ASTM D5219 describe body measurement landmarks and procedures** — cited from the
  roadmap. The standards' texts have not been read in this repository; they are confirmed against the
  documents in the measurement-standards chapter, which owns that verification.
- **EN 13402 / ASTM D5585 define size designation systems** — cited from the roadmap; same status.
- **AAMA/ASTM notch encodings and layer conventions** — recorded in the [interchange
  dialects](interchange-dialects.md) chapter (§3 for the layers, §6 for the withdrawal) with its own
  verification status.
- **ULID as the identity scheme** — a project decision, not an external claim; recorded in the
  decisions index.

## 9. What must be true in tests

- **Identity stability:** references survive split, merge, reverse and offset-fragmentation, or become
  visible repair tasks — never silently reassigned (§1.1).
- **Invariants at construction:** an invalid piece (open boundary, wrong winding, hole outside the
  boundary) cannot be built; the diagnostic names the invariant.
- **Dart intake conservation** within the numerical tolerance class.
- **Ease attribution:** `walk` reports a differential and attributes it to declared ease or to a defect.
- **Recipe determinism:** re-evaluating a design twice, and on two platforms, yields identical
  canonical output.
- **Unknown facts stay unknown:** a parameter in the `unknown` state has no value in the serialized
  form, and any export that needs it is blocked or badged per the policy matrix.
- **Save/load preserves semantics**, including drafting intent: two designs with identical contours but
  different recipes remain distinct.

## 10. Executable structural ontology at G1

Implementation contracts and examples live in the [executable ontology](ontology-implementation.md)
companion chapter. This keeps the normative object contract and growing API examples independently
bounded; all existing examples and local API vocabulary are preserved there.

| Content | Implemented scope | Deferred obligation |
| --- | --- | --- |
| MeasurementTable | Named stable bindings, canonical current inputs, unique id/token inventory | Design/evidence registry; evaluator; physical repeatability; G4 release policy |
| Piece | Immutable content/labels, pair-consistent inventories and owned structural state | G2 geometry; aggregate readiness |
| Point and range references | Journal resolution, endpoint choices and interval repairs | G2 geometric continuity; design/release validation |
| Physical cut copies | Explicit identities, exact quantity/orientation plan | G2/V1 physical transforms |
| Material | Canonical properties, owned collection and actual Piece assignments | Source truth; layout; G4 transformation; global Design |
| Notch | Semantic anchor, symbolic profile bindings | G4 physical geometry/encoding |
| Sewing graph | Copy-addressed spans, disjoint self-seams, explicit ease and stops | G2/G3 walking; recipe/profile values |
| SeamAllowance | Per-edge width origins, corner intent, symbolic inclusion | G2 bounded offsets; G4 target policy |
| Closure (zipper/hook-bar/button) | Stable instances/counts, canonical hole source, current targets; env_fly | G2/G3 hardware/derived hole length; registries; G4 profile fields |
| Notion placements | Stable physical-copy anchors/orientation, current validation | G2/V1 physical transforms; current registry validation |
| Pocket | Explicit copy/source composition, owned placement and opening intent | G2 contours; G3 opening execution/scope; current registries |
| Hem | Whole finish edge, depth/fold origins, current Facing links | G2/G3 executed folding; registries; G4 profile fields |
| Facing/Lining/Interfacing | Served Piece, recipe offset relationship, material intent | G2 offsets; registries; lining execution deferred to G7 |
| Gather | Physical span-side binding, borrowed intake/allocation | G2/G3 executed gathering/walking; current registries |
| Tuck/Pleat | Distinct immutable kinds with owned fold ranges and intake intent | G2/G3 executed folds/conservation; registries |
| Dart | Immutable owned apex/legs, intake and closing-operation intent | G2/G3 executed closure/intake; registry values |
| Grainline | Directed owned references and explicit angle/print intent | G2 straightness/actual angles; symbolic values |

[Garment construction examples](ontology-constructions.md) have their own bounded companion.
The companion chapters expose the validation boundary and its testable limits. These APIs do not
replace the command bus's future atomic design validation or grant production-release permission.

[Closure placement and descriptor examples](ontology-closures.md) are independently bounded.
