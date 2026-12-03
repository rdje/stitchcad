# Interchange dialects

> **Status:** normative specification, gate **G0** (roadmap ADR-0004, §7.5, and §11's G0 exit clause:
> "ADR-0004 (dialects) recorded"). Implemented by `sc-artifacts` from gate G2 — one named mode first —
> and validated receiver by receiver at G6. Terms are defined in the [glossary](glossary.md); every
> external claim carries a status from the [standards chapter](standards.md) §1.

A cutting room does not accept "a DXF". It accepts a DXF whose layers are named or numbered the way
its own software expects, whose layer 1 carries the line its knife follows, whose entities are of a
kind its importer reads, and whose size information arrives in the form its grading table does. Those
choices are not one standard with options; they are **dialects**, and the disagreement between them is
what rejects patterns.

So this chapter does two things. It fixes the axes a dialect is made of, so a target is a named point
in a declared space rather than a bundle of writer flags. And it refuses the thing the roadmap's
disposition log refuses: **there is no universal package.** An artifact that claims to serve every
receiver serves the ones nobody tested, and the refusal is a diagnostic
([envelope §10](feature-matrix.md), `env_universal_package`), not a caveat in a manual.

## 1. The axes of an export target

An export target is a tuple over six axes. Each axis has a closed value set, a token, and a party that
resolves it — because an axis nobody owns is an axis whose default was chosen by an implementation.

| Token | Axis | Values | Resolved by | In the registry as |
| --- | --- | --- | --- | --- |
| `layer_naming` | layer naming | AAMA named layers, ASTM numbered layers | the target | Layer naming |
| `dxf_version_target` | DXF release | R12, R13 | the target | Release |
| `cut_sew_swap` | line semantics on layer 1 | cut-as-1, sew-as-1 | the Factory Profile (§4) | — |
| `seam_allowance_policy` | allowance inclusion | included in the contour, generated downstream | the Factory Profile (ontology §4.4) | — |
| `grading_mode` | grading carriage | single size, base plus rules, embedded rules, all contours | the target (§8) | Grading carriage |
| `entity_policy` | entity policy | polyline only | the release (§6) | Entity policy |

The last column is what makes the registry checkable in both directions: an axis the target resolves
must be a column of §2, and a column of §2 must be an axis declared here, so neither a silent axis nor
an undeclared one can appear.

Two rules make the space honest rather than merely large:

- **A tuple nobody has validated is not a target.** The registry in §2 is the list of targets; a
  request for a combination it does not carry is refused with `dialect_unregistered`, naming the
  nearest registered target and the axis that differs. Combinatorial possibility is not a capability.
- **Every axis value is recorded in the artifact's receiver-config record (§10).** A receiver's
  expectation and our output are then comparable as data, which is what makes a G6 finding scoped to
  that receiver and version instead of an argument.

## 2. The target registry

| Target | Layer naming | Release | Grading carriage | Entity policy | Proven at |
| --- | --- | --- | --- | --- | --- |
| `dxf-aama-named` | AAMA named | R12 | single size, then base plus rules | polyline only | G2 (the one mode its exit names), G6 receivers |
| `dxf-astm-num-r13` | ASTM numbered | R13 | single size, then embedded rules | polyline only | G2, G6 receivers |
| `plt` | not applicable — a pen map (§9) | not applicable | single size | polyline only | G4 outline and boundary layout, receiver validation pending |
| `pdf-a0` | not applicable — pages (§9) | not applicable | single size | curve preserving | G2 print check |

The two DXF targets differ on more than layer names, and the difference is the reason both exist: the
AAMA-named target is the one a plotter-and-marker workflow expects, and the ASTM-numbered target is
the one a cutting room enforcing D6673's numbered convention expects (§6). Neither is a superset of
the other, so neither is a default.

Adding a target is adding a row here **and** a validation at G6 with a named receiver and version. It
is never a writer flag, and a target whose validation lapses (a receiver upgrade changes its
importer) is a finding that removes the row rather than a warning nobody reads.

All DXF writers preserve a unique block's authored spelling. They refuse a
case-only collision such as “front_M” with “FRONT_M” in one file. This applies
to the single-size file and all three grading carriages. AutoCAD's block table
compares symbol names without regard to case. [Autodesk symbol tables](https://help.autodesk.com/cloudhelp/2018/PLK/OARX-DevGuide/files/GUID-83ABF20A-57D4-4AB3-8A49-D91E0F70DBFF.htm)

The [named DXF release candidate](command-line.md#preparing-a-named-dxf-release-candidate)
uses the one-size R12 carriage. Its `CUT` layer carries the full cut contour,
with seam allowances included. The file and its companion share one manifest
and a single package identity.

## 3. The layer table, in both naming modes

The numbered convention below is the one the roadmap's ADR-0004 records as corrected; its status is
`cited-from-roadmap` (§12), which permits naming the layers and stating their role and forbids quoting
a clause of a standard nobody has read here. The **StitchCAD object** column is this project's own
mapping — a decision, not a claim about either convention.

| ASTM layer | Carries | StitchCAD object | AAMA name |
| --- | --- | --- | --- |
| 1 | the cut boundary, plus SST on the ASTM path (§5) | `Piece` outer boundary, allowance-resolved per §4 | CUT |
| 2 | turn points | a `POLYLINE` vertex where the boundary changes direction | CUT |
| 3 | curve points | the tessellation vertices of an approximated curve (§7) | CUT |
| 4 | V and slit notches | `Notch` of type V or slit | NOTCH |
| 5 | grade reference | `grade_point` entities (ontology §1) | REF |
| 6 | mirror line | the axis a mirrored pair was mirrored about | REF |
| 7 | grainline | `Grainline`, directed | DRAW |
| 8 | internal lines | internal construction lines: fold, dart leg, placement | INTCUT |
| 9 | stripe reference | the stripe half of the dual grainline reference (ontology §4.6) | REF |
| 10 | plaid reference | the plaid half of the same | REF |
| 11 | internal cutouts | a `Piece` hole, oriented opposite to the boundary | INTCUT |
| 12 | intentionally blank | nothing — and writing anything here is a defect | — |
| 13 | drill holes | `Notch` of type drill | DRILL |
| 14 | the sew line | the net line, allowance excluded | DRAW |
| 15 | annotation text | label data (ontology §4.1) | TEXT |
| 80–83 | T, castle, check and U notches | `Notch` of the matching type, staged by gate (§11) | NOTCH |
| 84–87 | quality-validation curves | **nothing in v1** — the model has no such object, and inventing one would put geometry in an artifact that no design authored | — |

Three rules follow, and each is checkable:

- **One layer, one meaning.** Every layer above is claimed by exactly one object family, and layer 12
  is claimed by none. A writer that puts two kinds of geometry on one layer has made the receiver's
  reading ambiguous, which is the D27 defect class in a file format.
- **The AAMA column is not a translation of the ASTM column.** Seven names cover seventeen numbered
  layers, so the named mode carries strictly less separation: turn points, curve points and the cut
  boundary share CUT, and a receiver reading CUT cannot tell them apart. That loss is declared here
  and appears in the loss report of an import (§7), rather than being discovered by a partner.
- **A layer nothing writes is written as absent, never as empty geometry.** Layer 12 and layers
  84–87 are absent from the entity list; a receiver that requires them is a G6 finding with a name,
  not a reason to emit placeholders.

## 4. Cut-as-1 and sew-as-1

Layer 1 carries either the **cut** line (the allowance is outside it, the knife follows it) or the
**sew** line (the net line, the allowance is generated downstream). Which one is a Factory Profile
parameter with an artifact effect, resolved per receiver, recorded in the manifest, and never inferred
from the design.

The hazard is the reason §4 exists as its own clause: a receiver that expects cut-as-1 and gets
sew-as-1 cuts a piece one allowance smaller than intended, and the file looks correct to both sides.
The roadmap records the swap as a top rejection cause, so three rules bind:

1. **It is a mapping, not an inversion.** The geometry keeps its meaning — a `SeamAllowance` is still
   attached to its edge, a net line is still a net line (ontology §4.4). The profile decides which of
   the two the target's layer 1 carries, and the other goes to the layer §3 gives it.
2. **The choice is recorded where a reader can see it without opening the file**: the receiver-config
   record (§10), the release manifest, and the printed label of a piece where the target's convention
   permits text.
3. **An unresolved expectation is a refusal.** A profile that names no line semantics for a target
   produces `dialect_line_semantics_unresolved` rather than a writer default, because a default here is
   a wrong cut at somebody else's factory.

## 5. Blocks and metadata

- **One BLOCK per piece**, named `[piece]_[size]`, with **no nested INSERTs**. A piece is the unit a
  cutter, a marker and a label all agree on, so it is the unit the file carries; nesting would make a
  receiver's piece count depend on its traversal.
- **SST (Style System Text) on layer 1**, with a case-sensitive syntax, and **PST (Piece System
  Text) per piece**. Both are mandatory on the ASTM path and are metadata, not annotation: they are
  what lets a receiver bind geometry to a style and a piece without a human re-keying either.
- **Golden files validate the metadata blocks, not only the geometry.** A byte-stable contour with a
  missing PST is a rejected artifact, so the G2 golden harness compares the blocks as part of the
  artifact and the G6 receiver validation reads them back.
- The exact field content of SST and PST is **not specified here**: the syntax is case-sensitive and
  receiver-specific, so its fields are a receiver-config matter recorded per validated receiver (§10)
  and confirmed at G6, not a table this chapter could invent.

## 6. Release profiles: R12 and R13

**ASTM D6673-10 is withdrawn** (January 2019, with no replacement), and this repository implements its
numbered-layer convention as a **de-facto convention** because cutting rooms still enforce it. Nothing
here claims conformance to it, to a withdrawn standard or to a current one
([standards chapter](standards.md) §1 and §6). The specification it names as its carrier is AutoCAD
R13 DXF.

| Entity | Written | What it carries, or why it is refused |
| --- | --- | --- |
| `POLYLINE` | both releases | every boundary, internal line, grainline and mirror axis — one entity family for all of it |
| `VERTEX` | both releases | a `POLYLINE`'s vertex, with a **bulge** where an arc ends there, so a circular arc is carried exactly and never tessellated (units §4) |
| `LINE` | both releases | a single straight segment where a receiver expects one: a grainline, a mirror axis |
| `POINT` | the numbered target | a drill hole on layer 13, a coded notch on layer 4, and a turn or curve point on layers 2 and 3, because the convention says those layers hold points. [Notch types](notch-types.md) gives each |
| `TEXT` | both releases | SST, PST and label data — single-line, because a multi-line entity's layout is the receiver's to decide |
| `INSERT` | both releases | one per piece, referencing that piece's `BLOCK` (§5) |
| `BLOCK` | both releases | the piece container (§5), never nested |
| `ARC` | never | a standalone arc is refused although its geometry is exact as a bulge: a receiver accepting only `POLYLINE` is the case the entity policy exists for, and two families for one boundary is two ways to disagree |
| `CIRCLE` | never | the same reason; on the named target a drill hole is a closed `POLYLINE` of bulged vertices |
| `LWPOLYLINE` | never | a later release's lightweight form, and a receiver's acceptance of it is not established (§12) |
| `SPLINE` | never | a NURBS-class entity, which the envelope defers ([envelope §3](feature-matrix.md), `env_nurbs`) |
| `MTEXT` | never | multi-line text layout is receiver-dependent, so a label is one `TEXT` per line |
| `HATCH` | never | a fill is presentation, and an artifact carries cut and sew geometry |

The written set is the same for both releases but for `POINT`, which the numbered target needs because
the convention says layers 5, 6, 7, 9, 10 and 13 cannot hold a polyline. Otherwise the difference between
them is the layer naming and the metadata blocks, not the entities.

- **The entity policy is polyline-only**, which is an axis value (§1) and not an implementation
  convenience: a Bézier is tessellated at the declared bound (§7), an arc is carried exactly as a
  bulge, and the file carries no entity a legacy importer has to guess at.
- **DXF carries no intrinsic unit.** A length in a DXF file is a number whose meaning is an agreement
  between writer and reader, so the unit is **declared in the receiver-config record and agreed with
  the receiver**, never inferred from the file, and a receiver whose expectation is unknown is refused
  rather than assumed to be millimetres or inches.
- **The revival work the roadmap names is watched by nobody here yet.** A committee's activity is not
  observable without access this repository does not have, so the claim stays
  `unverified-with-owner` with the procurement seat as its owner (§12).

## 7. Tessellation policy

A polyline-only target approximates the curves it cannot carry exactly. The policy is declared rather
than tuned:

- **an arc is not approximated.** It travels as a bulge on the vertex that ends it (§6), so the
  geometry is exact and the loss report classifies it as preserved;
- **a cubic Bézier is tessellated**, at the T2 class bound of 100 µm for polyline-only targets
  ([units §3](units-and-tolerances.md)), which is a property of the target and not of a piece;
- geometry is computed entirely in internal units and flattened once, at serialization, so a
  flattening never feeds precision back into the model (units §2.1);
- every approximated edge is **recorded in the loss report as approximated**, with the achieved
  deviation, and the bound is published with the artifact;
- a curve that cannot be flattened inside the bound **fails the export** rather than shipping a
  coarser approximation — the offset engine's rule (units §6) applies to tessellation as well;
- an **import** classifies each entity it reads as preserved, approximated, omitted or unsupported,
  and the two naming modes' losses of §3 appear there too.

## 8. Grading carriage

Three modes, separately validated, never combined into one file:

| Mode | Carries | Canonical use |
| --- | --- | --- |
| base plus rules | the base size's geometry, plus a `.rul` table of per-point deltas | the canonical interchange of the AAMA era, and this product's default at G3 |
| embedded rules | the base geometry with an identifier at each point, on numbered layers. The pages read so far hold no place in a DXF for a delta, so a receiver also needs the table it names ([Grading a garment](grading.md)) | the ASTM path |
| all contours | every size's finished contour, with no rules | a named option for receivers that grade nothing |

The `.rul` attributes — incremental against cumulative, stack point, fixed perimeter, smoothing — are
given StitchCAD semantics in the [instantiation paths](instantiation-paths.md) chapter, which also
states what is lost between that carriage and measurement-driven regeneration. This chapter fixes only
which mode a target carries, and the rule that **a mode is validated receiver by receiver**: an
all-contours file that one importer reads is evidence about that importer, and nothing else.

## 9. HPGL/PLT and PDF

- **`plt`** — the plotter path. Coordinates are in plotter units, one unit being exactly 25 µm from
  1 016 units per inch ([units §2](units-and-tolerances.md)); the **pen map** (`hpgl_pens`) assigns a
  pen to each function — cut, draw, notch, drill — and is part of the receiver-config record, because a
  pen number is a machine setting and not a property of the geometry. Scale is declared, never fitted.
- **`pdf-a0`** — the review and print path, curve preserving: an A0 page, or A3/A4 **tiled** with
  overlap, registration marks and page order, plus a printed **scale square** of declared size. A piece
  that does not fit is tiled or the export fails; it is **never rescaled**, because a rescaled print is
  a pattern nobody drafted and the scale square exists to prove it with a ruler (a T5 check, units §3).

### A fixed-scale plotter outline

`write_hpgl_outline` in `sc-artifacts` writes one closed contour with an explicit positive pen
number. It moves the contour's lower bounds to plotter coordinate `(0, 0)`. It rounds each
translated coordinate to the nearest 25 µm, removes consecutive repetitions and
refuses a collapsed or crossing contour. Long paths retain pen contact between coordinate batches.

For example, the frame for a one-inch square is `IP0,0,1016,1016;`. The following
`SC0,1,0,1,2;` makes one drawing unit equal one plotter unit on both axes. The
canonical companion records the translation, frame, pen and measured quantization. This is
a command stream for a receiver already in HPGL/2 mode. [HP PCL 5 Technical Reference, chapters 17 and 19](https://www.hp.com/ctg/Manual/bpl13211.pdf#page=91)

For a drawing, `write_hpgl_boundaries` takes the usable roll width and separate draw and cut
pens. It places pieces in name order, filling one row before moving up the roll.
The combined cut and sew bounds of each piece reserve its space, with a 5 mm gap between
neighbours. For example, two 25.4 mm pieces fit side by side in 55.8 mm. A third piece
starts a new row when it cannot fit beside the first two. Each cut contour retains its
original scale. The sew contours plot first, then the cut contours.

The drawing record retains the roll width, placement of each piece, pen choices and
flattening result. The layout refuses a piece that cannot fit.

The [HPGL release candidate](command-line.md#preparing-an-hpgl-release-candidate)
keeps the fixed scale and records the actual used pens. Production separates
used cutting and cut-notch channels from drawing and drill-mark channels. For
example, assigning both cut and draw to pen 7 refuses preflight. The receiver
evaluation checks how those numeric selections map to mounted tools.

`write_hpgl_paths` adds grainlines and internal lines to the draw pen. It adds
authored notch strokes and two-millimetre crosses centred on drill marks to their
own pens. The layout includes the ends of those strokes. It groups marks by pen
and lifts between disconnected strokes. It plots these functions before the cut
boundaries. It requires a notch or drill pen only when that function occurs in
the drawing. The companion names the pens used and how each mark is represented.

The path writer emits geometry for review. These crosses and notch strokes carry
no receiver-specific drill or notch instruction.

`write_hpgl_draft` adds a label with each piece's name, size and cut quantity.
It plots the authored labels at their placed anchors. Each piece carries **DRAFT -
UNAPPROVED** and a draft with assumed pens also shows **ASSUMED PEN MAP**. The
writer reserves space for the labels before placing pieces and refuses a labelled
piece that cannot fit. A label uses printable ASCII. The `LB` command ends with
ASCII end-of-text, so punctuation such as a semicolon stays in the label.
Labels use 2 by 3 mm nominal characters and plot on the draw pen before cutting.
[HP PCL 5 Technical Reference, chapter 23](https://www.hp.com/ctg/Manual/bpl13211.pdf)

The tests run with `cargo test -p sc-artifacts --test hpgl`. The [profile export
command](command-line.md#exporting-a-factory-profile-hpgl-draft) binds the used pen roles to the
saved profile and writes their provenance beside the plot. The plot labels a preferred pen map,
assumed scalar values and any scalar preferences the candidate applied or replaced. The companion
preserves the used values and any differing preferred value. The profile's cutting width limits the
cut boundary across its grain. The receiver roll width limits the placed footprint of cuts, marks
and labels. A minimum knife radius checks the retained source bends before plotter quantization.
The settings apply to the exported geometry, including any material compensation. The plot marks
assumed and preferred material values. An open value that permits drafting gets an
**UNCOMPENSATED MATERIAL** label and a companion entry naming the unresolved field.

An open seam-allowance policy can limit the output to review paths. The plot marks
**CUT CONTOUR OPEN** and retains the sew boundary, grain, internal lines, labels and
independent drill crosses. Cut-bound notches and their pen are omitted along with the
cut contour. The companion lists the affected pieces and each piece's omitted notch count.

A resolved included allowance keeps the full cut contour. Excluded allowance plots the net contour
with the cut pen and leaves the authored cut notches out. The plot is marked **ALLOWANCE ADDED
DOWNSTREAM**, and the companion records the selected mode and omissions. For example, an 11 mm
width limit can accept a 10 mm net panel and refuse its 11.99 mm allowance-bearing contour. The
minimum knife radius checks the corresponding net or offset source curve.

When a complete cut contour carries open notch geometry, the permitted draft keeps that contour
and its anchors. The plot marks **UNRESOLVED NOTCHES OMITTED** and still shows its independent
drills. The companion names the open field, the resolution request and the omission count per
affected piece. A blocking effect applies when the draft uses the notch geometry.

A resolved profile uses the authored anchor and direction to plot a `slit` or `V`.
It applies the depth and the V's explicit width in physical units after any material
compensation. The companion records the selected dimensions and whether the mark is a
slit or V. Assumed or preferred geometry is visible on the plot. A V whose mouth
collapses at 25 µm plotter resolution is refused. The strokes remain drawn geometry.

The plotter library's `write_hpgl_draft_with_logical_notches` accepts prepared settings
for each logical binding. A two-arm mark keeps its arms together while the writer checks
its mouth at plotter resolution, even alongside ordinary slit marks. An omitted bound
mark uses no pen. Emitted bound marks are recorded as `bound_profile_strokes`.

In a [pinned HPGL draft](command-line.md#exporting-a-factory-profile-hpgl-draft),
`factory_profile.notch_context` selects sample or production dimensions for the bound
cut marks. The companion's `factory_logical_notches` records each used role and the
affected pieces. For a 2 mm depth and 3 mm mouth, the two plotted arms reach 80 units
inward and their mouth spans 120 units. An allowed omission retains the cut outline,
qualifies the plot, and requires a notch pen only if other strokes use it.

The [HPGL production check](command-line.md#checking-hpgl-inputs-for-production)
runs the same plot geometry and layout with production policy and an exact saved
profile. It uses production notch dimensions, checks the available roll width
and returns the unapproved record. A used open material value blocks production.
For example, a piece with a 110 mm cut span can pass the profile's 111 mm
width limit and still be refused by a 100 mm usable roll.

Receiver comparison needs a known-good plot, the device model, its configuration and the
operator's observations. The file records logical pen assignments. Receiver behavior can
differ. The printer described in HP's PCL 5 reference maps pen numbers above 1 to pen 1.
[HP PCL 5 Technical Reference, Select Pen](https://www.hp.com/ctg/Manual/bpl13211.pdf#page=234)

| Name | Meaning |
| --- | --- |
| `write_hpgl_outline` | Low-level writer for a single closed plotter contour |
| `write_hpgl_boundaries` | Lay out the cut and sew boundaries of a drawing on a roll |
| `write_hpgl_paths` | Plot boundaries, grain, internal lines, notches and drill crosses by pen |
| `write_hpgl_draft` | Add labels and visible draft qualifications to those paths |
| `write_hpgl_draft_with_notices` | Add named qualifications to both the plot and its companion |
| `write_hpgl_review` | Plot a labelled review of sew lines and independent marks |
| `write_hpgl_draft_with_notch_geometry` | Plot an authored, slit or V notch geometry with draft qualifications |
| `write_hpgl_draft_with_logical_notches` | Plot prepared bound geometry alongside authored or profile-shaped marks |
| `bound_profile_strokes` | The notch pen emits at least one prepared bound mark |
| `LB` | Plot printable label text at the current position |

## 10. What every export records

The **receiver-config record** travels with the artifact and is part of the release manifest's
identity, so a dispute is about data and not about memory:

| Field | Why it is there |
| --- | --- |
| target token (§2) | which named dialect this is |
| every axis value (§1) | so a receiver's expectation is comparable field by field |
| the declared unit | DXF has none intrinsically (§6) |
| tessellation bound and the achieved maximum (§7) | so an approximation is published, not discovered |
| pen map, where the target has one (§9) | a pen is a machine setting |
| writer identity and version | a G6 finding is scoped to a receiver *and* a writer version |
| the design and profile revisions, and the approval state | the release contract's binding |

A record whose fields are prose is not a record: each field above is a stable token with a typed
value, and the localization of any human-readable summary is a presentation layer over it (the
[internationalization chapter](i18n-architecture.md) §3's rule).

## 11. Diagnostics

| Token | Raised when | Required arguments |
| --- | --- | --- |
| `dialect_unregistered` | a target combination the registry does not carry is requested | the axes asked for, the nearest registered target, the axis that differs |
| `dialect_line_semantics_unresolved` | a profile names no cut-as-1 or sew-as-1 for a target whose layer 1 needs one | the target, the profile, the two readings |
| `dialect_unit_undeclared` | a receiver's expected unit is not recorded and cannot be agreed | the target, the receiver, the candidates |
| `dialect_tessellation_bound` | a curve cannot be flattened inside the target's declared bound | the edge, the bound, the achieved deviation |
| `dialect_metadata_missing` | SST or PST is required by the target and the design cannot supply it | the block, the piece, the field |
| `env_universal_package` | one artifact is asked to serve every receiver | the receivers named, the registered targets instead |
| `env_notch_type` | a notch type staged past v1 is asked for on a target that would carry it | the requested type, the v1 set, the gate that owns it |

The last two are the [envelope](feature-matrix.md) §10's, raised here rather than duplicated: where a
refusal is about the supported envelope, the envelope's token is the one an agent sees, so two token
sets never compete for one refusal.

## 12. Verification status of the external claims in this chapter

- **The numbered layer table, the AAMA named set, the BLOCK/SST/PST requirement, the R12/R13 carrier
  and D6673-10's withdrawal** are all `cited-from-roadmap`: the roadmap records them with their own
  peer-review provenance, and [standards §2](standards.md) registers both designations with this leaf
  as their owner. Naming the layers and stating their role is permitted; quoting a clause is not, and
  nothing here does.
- **Two facts about DXF itself are `read-external`**, read on `2026-09-30` at
  `https://en.wikipedia.org/wiki/AutoCAD_DXF`: that Autodesk publishes the DXF specification
  *incompletely* ("Autodesk now publishes the incomplete DXF specifications online"), and that some
  object types are undocumented. Both support the position this chapter takes — a writer cannot conform
  its way to certainty in this format, so the oracle is a receiver reading the file back, which is what
  G6 does — and neither upgrades any claim about a standard.
- **Which entities each release defines, and which a given importer accepts, is
  `unverified-with-owner`.** The entity table in §6 states what this product writes and refuses; the
  claim that a receiver accepts it is established only by that receiver, so its owner is `G2-2D` for
  the writer and G6 for the validation, and until then no target is described as compatible with
  anything.
- **The mapping in §3's third column, the registry in §2, the axes in §1 and every rule in §4–§11 are
  project decisions**, recorded in
  `docs/decisions/decision_adr-0004-interchange-dialects.md`. Where a receiver disagrees, the receiver
  is right about itself and the row changes.
- **D6673's revival work is `unverified-with-owner`** with the procurement seat as owner
  ([governance §8.1](../governance.md), held acting): observing a committee needs access this
  repository does not have, and a watch nobody performs is not a control.

## 13. What must be true in tests

- Every registered target exports the reference skirt deterministically: two runs, one byte string
  (G2's exit names one mode; the others follow at G3 and G6).
- Layer content is exactly §3: one meaning per layer, layer 12 absent, layers 84–87 absent, and a
  writer that puts a second kind of geometry on a layer fails.
- The named-layer target's loss report states the separation CUT cannot carry (§3), and an import
  round-trip reports it rather than silently accepting it.
- cut-as-1 and sew-as-1 exports of one design differ only in which line layer 1 carries; the net lines
  of the two are identical, which is the fixture's own obligation ([reference skirt §12](reference-skirt.md)).
- SST and PST are present, case-correct and byte-stable on the ASTM path, and a golden comparison that
  ignores them fails.
- No entity outside §6's written set appears in either release profile, and a curve that cannot meet
  the §7 bound fails the export instead of shipping coarser geometry.
- Each grading mode is a separate artifact and a separate validation; a file carrying two modes does
  not exist.
- The receiver-config record is complete for every artifact: an export with an undeclared unit or an
  unresolved line semantics is refused, not written.
- A PDF whose piece does not fit the page is tiled or refused, and its scale square measures true with
  a ruler at T5.
