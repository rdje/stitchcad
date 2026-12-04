# Release and approval

> **Status:** normative specification, gate **G0** (roadmap §9, and §8.2's artifact policy matrix, which
> the [glossary](glossary.md) routes here). Implemented from gate G4 — the evidence store, the policy
> matrix and the Profile Editor — and consumed by G7's scoped production declaration.
> [Governance §4](../governance.md) owns who signs a golden file; this chapter owns what a package is
> and what an approval binds to.

A release package is the only thing a factory cuts from, and the only thing an approval can mean. So
this chapter fixes three things that are easy to blur: what the package **contains** (a manifest whose
every field has a source), what an approval **binds to** (the package's identity, and nothing else), and
what a claim **is evidence for** (a scope, never a certificate).

## Input API vocabulary

These names describe existing request schemas and missing-content refusals; they do not seal a package.

| API token | Meaning |
| --- | --- |
| `CommandRelease` | Shared Design/actor/revision snapshot plus preparation or approval input |
| `NoArtifacts` | PrepareReleaseError::NoArtifacts: no requested artifact content supplied |
| `BlankAlgorithm` | PackageIdentityError::BlankAlgorithm: original empty/whitespace algorithm label |
| `EmptyDigest` | PackageIdentityError::EmptyDigest: no digest bytes for the supplied algorithm label |

## 1. What a release package is

A package is an **immutable set**: the artifacts, the manifest that describes them, and the evidence
records the manifest cites. Detached approval records are related to this content package, not
additional members of its hashed subject. Three properties are normative:

- **A package is a candidate until a human approves it.** Generating artifacts produces a candidate with
  an identity; approval is a separate act that binds to that identity (§3).
- **A package is never edited.** A change to any input or artifact produces a *new* candidate with a new
  identity, and the prior approval stale-ifies (§3). There is no in-place amendment, because an amended
  package is a package nobody approved.
- **A package is complete or invalid.** Completeness is checked against the declared construction (§4),
  not against the geometry: a valid file missing a piece is an invalid package.

## 2. The manifest, field by field

Every field carries its source, because a manifest field nobody can trace is an assertion. The
**roadmap §9 field** column quotes the clause this table realises, and the census in §10 compares the two
lists.

| Field | Roadmap §9 field | Carries | Source |
| --- | --- | --- | --- |
| `design_revision` | design revision | the design's entity id and revision counter | ontology §3.1 |
| `inputs` | inputs (measurements, materials) | the measurement table, the ease set and the materials, each at a revision | ontology §2.1, §2.2, §6 |
| `resolved_profile_versions` | resolved profile versions | every Factory Profile consulted, by id and version, plus the resolved value of each parameter used | roadmap §8, governance §3 |
| `sizes_and_pieces` | concrete sizes/pieces | the size set at a revision, and per size the piece list with multiplicity, pairing, fold and material | size sets §2, ontology §4.1 |
| `engine_and_exporter_config` | engine + exporter config | the generator's version, the target token and every axis value, the tessellation bound, the canonicalizer's version | [interchange §1, §10](interchange-dialects.md) |
| `artifact_hashes` | artifact hashes | one digest per artifact file, with its byte length | this chapter §3 |
| `validation_results` | validation results | frozen sealing-time checks, verdicts, tolerance classes and earned states | §5, units §3 |
| `unresolved_assumptions` | unresolved assumptions + dispositions | every `assumed` and `unknown` value the package depends on, with its state, its owner and its disposition | ontology §5, §8 below |
| `approval_binding` | approval binding | fixed detached binding; actual human/scope/date live in identity-bound approval records | §3, §6, §7 |

Two rules keep the manifest honest rather than merely long:

- **No field is optional and no field is prose.** Each is a stable token with a typed value; a field
  whose value is not available is present and unresolved, never absent, because an absent field and an
  empty one are different claims and only one of them is checkable.
- The manifest takes no generated wall-clock value. The human act's date belongs to its detached
  approval record (ontology §7's canonicalization rule).

The [command line](command-line.md#previewing-the-release-manifest),
[browser](browser-capabilities.md#preview-a-production-manifest) and
[desktop](native-desktop.md#preview-a-production-manifest) preview these nine
fields for one checked artifact and companion. Each uses the current
design revision and measurements, the recipe and drawing description digests,
the exact saved profile decisions, and the engine and writer settings. It groups
the drawn pieces by size and records their quantities. A validated native
size set carries its design revision, the authoring order, the input overrides
and the size labels carried by the checked artifacts. A declared native ease set
records its own revision, the design revision, and each validated mapping from a
body measurement to an evaluated garment POM. An omitted ease set appears as
a production blocker. Authored material references
carry the identity, source and revision used per piece. A facing without an
assignment appears as an open production dependency. The cut plan records
the cutting side, quantity, pairing, fold and label data against each piece.
The detached binding is present for review. Package completeness stays pending
and the preview keeps the file pair in memory.

Each open source carries an `owner` record. An omitted ease set names the
design identity and revision to update. An assumed shrinkage value names the
saved Factory Profile edition, including its content digest. Where a job layer
contributes a decision, the composition record retains its separate source.

## 3. Identity, approval and stale-ification

**A package's identity is the digest of its canonical manifest**, which includes every artifact hash, so
the identity changes if any byte of any artifact changes. Approval binds to that identity and to nothing
else — not to a design, not to a style number, not to "the latest".

The [native preparation command](command-line.md#combining-release-artifacts)
seals one or more distinct full-allowance PDF, named R12 DXF and HPGL targets
with their provenance companions. The printed PDF can carry a declared fold.
The [browser](browser-capabilities.md#prepare-a-release-candidate) and
[desktop](native-desktop.md#prepare-a-release-candidate) apply the same
checks to the selected target. The browser can also
[prepare several distinct targets in order](browser-capabilities.md#combine-release-targets)
and saves the candidate in its project image. The desktop saves it in
the open project folder.
Browser candidate downloads use the saved manifest's identity and member
digests to verify the exact package files.
The manifest
preserves each request's exporter configuration and exact saved profile in the
authored order. With multiple targets, each profile assumption names the target
that used it. Preparation refuses member collisions, checks completeness and
verifies identical bytes from two production renders per target. The manifest
records `generated` and `internally checked`. Saving stores the manifest and all members under
`release-candidates/<sha256>/`. A repeated preparation verifies the existing
inventory and bytes. A conflicting member refuses the whole operation.

D239's director ruling fixes `approval_binding` as a stable detached descriptor. It contains no human
values, record list or self digest. A separate immutable approval record names the exact candidate,
authenticated human, reviewed scope and date of that human act. No record means no approval.
This normative placement skeleton uses type labels, not actual identities or a chosen hash encoding:

<!-- approval-placement-v1 -->
```json
{
  "manifest": {"approval_binding": {"kind": "detached"}},
  "approval_record": {
    "package_identity": "candidate_identity",
    "approver": "authenticated_human",
    "scope": "reviewed_scope",
    "date": "human_act_date"
  }
}
```

ApprovePackage appends the record without rewriting the manifest or artifact set. Attaching a receipt
for delivery does not put its bytes into that content identity. Withdrawal appends another record;
prior records remain readable. Values in a record cannot grant human authority by themselves.

**Reviewed release input schemas.** sc-core `PrepareRelease::new(artifacts)` requires a nonempty
ordered `Vec<ArtifactPayload>`; empty input returns `NoArtifacts`. Order and repetition stay explicit.
`CommandRelease` binds `ReleasePayload::PrepareRelease` to the shared exact Design/actor/revision snapshot.
Its identity derives release/generate metadata, without mutation retry/group fields or an approval grant.
Execution must check actual outputs/companions, collisions/completeness and production policy/dispositions,
then seal the fixed binding and compute identity. Constructors create no files, candidate or approval.

**Implemented approval intent.** `PackageIdentity::new(algorithm, digest)` preserves an opaque label
and exact bytes; `BlankAlgorithm`/`EmptyDigest` refuse missing content. Support/width/hash truth needs
actual candidate lookup. `ApprovePackage::new(identity, ApprovalScopeTarget::from_entity_id(scope))`
retains an exact scope record (§6). ReleasePayload derives human-only approve metadata. Actor claims
remain untrusted, including Human; execution must verify actual identity/grant/evidence/scope.
Constructors create no approval/date or manifest edit. The human-act date belongs to the detached record.

- **Any input or artifact change creates a new candidate** and stale-ifies the prior approval. A stale
  approval is not deleted: it remains as a record of what was approved, when, by whom and over what
  scope, and it is *void* for the new candidate.
- **Approval is never inherited.** A candidate that differs by one byte from an approved package is
  unapproved, and shipping it is `release_identity_changed`. The rule is deliberately blunt: the
  alternative is a similarity threshold, and a threshold is a guess about which differences a factory
  cares about.
- **The chain is visible.** A candidate names the approvals it stale-ified, so a reviewer can see what
  changed between the package a factory accepted and the one being offered.

## 4. Package completeness

Completeness is checked against the **declared construction**, not against the artifacts' internal
validity: a geometrically valid file missing a piece is an invalid package.

| Checked against | The check |
| --- | --- |
| the piece list | every piece the design declares is present in every artifact that claims to carry it, at its declared multiplicity and pairing |
| the size set | every size the package claims is instantiated, and no size is present that the package does not claim |
| cut instructions | fold edges, mirrored pairs, face/wrong side and label data are complete enough to cut without consulting anything else (ontology §4.1) |
| material assignments | every piece names a material, or the package records the assignment as unresolved and the policy matrix (§8) decides |
| companion files | every artifact the target's convention requires — a `.rul` where the grading carriage is base plus rules, a provenance sidecar where a cell says so, a tech pack where the order asks for one |
| the sewing graph | every piece is accounted for by a span or by a declared non-sewn attachment ([reference skirt §8](reference-skirt.md)) — the account the fixture's own instrument derives |
| notions | every closure the design declares appears in the notions list, with the counts the geometry implies |

The reference fixture states its own completeness obligation in exactly this shape — 5 pieces, 2 notched
side-seam pairs, 1 zipper, 1 hook and bar, and a notions list that matches ([reference skirt
§12](reference-skirt.md)) — which is what makes it the right first package to check.

The reference release replay produces one landscape A0 candidate for size M
with its centre-front fold, paired zipper openings and waistband hardware.
The profile and construction declarations are inputs to the replay, and the
PDF, companion and manifest are generated in the project directory. [Reference
skirt release replay](reference-skirt.md#prepare-the-complete-reference-pdf-candidate)

The [native cut instructions](command-line.md#previewing-the-release-manifest)
check the piece names and quantities, require reciprocal named pairs, and bind
a declared fold to one live, straight, allowance-free boundary edge. The manifest
preview reports this source information for review. For a full-allowance PDF,
preparation checks the current sew boundary against that named edge and locates
the corresponding straight run on the cut boundary. It opens both paths at the
fold and draws a separate dash-dot guide to the outer cut endpoints. A cut
notch touching the guide refuses preparation. The exporter record identifies
the guide endpoints in whole micrometres after any material compensation.
Named DXF and HPGL package preparation currently requires flat pieces.

Prepared PDF, named DXF and HPGL take the material, colorway, cutting side and
pairing on each piece's label from the checked cut declarations. Each companion
records the exact line under `cut_labels`. For example, a flat piece cut face up
from natural Main cloth carries `Main cloth, colorway natural, face up` in all
three formats. [PDF label placement](pdf-output.md#checked-cut-labels)

The native sewing account includes the walked spans and the authored fused
attachments to other drawn pieces. A missing account appears as an open
production dependency. For example, the waistband interfacing can account for
its attachment by naming the waistband and the fused method. A registered
seam must walk with positive lengths within the declared ease and tolerance.

For native buttons, the preview joins each declared quantity to the actual paired
placement. With one cut copy on each side, one pair requires one button. A
missing inventory entry or a repeated piece without physical copy allocation
stays unresolved. The preview retains the placement and the declared count.
The entire hole must stay inside the sew boundary, including on a concave
piece. The [prepared PDF](pdf-output.md#button-and-buttonhole-marks) marks the
centre and the full buttonhole span. Its companion records their coordinates
after any material compensation.

A native centred zipper similarly needs one inventory unit for two placed
sides when there is one copy of each piece. Its opening runs from each side's
seam start along its actual straight sew line, for the same evaluated recipe
length. The reference skirt's opening is 180 mm on both centre-back pieces.
The draft refuses coincident or touching zipper openings on the same piece,
including openings authored under different seam names.
The [prepared PDF](pdf-output.md#centred-zipper-openings) carries both of its
sewing marks. Preparation refuses a target that cannot carry the declared
placement. With material compensation, the companion and manifest exporter
record both rendered openings, and the notion inventory binds the recipe length.

A hook-and-bar inventory unit contains one placed hook and one placed bar.
Both can attach to the same cut copy of a waistband. The preview checks two
distinct attachment points on that piece, inside its sew boundary, and records
the evaluated directions. The [prepared PDF](pdf-output.md#hook-and-bar-marks)
labels both anchors and shows their directions. Its companion records those
placements in the drawing's coordinates after any material compensation.
Purchase specifications and evidence of the finished
assembly remain production review inputs.

## 5. The graduated acceptance states

Six states, in this order, each earned by evidence and none implied by another. The order is the
roadmap's; the evidence column is this chapter's.

| State | What it claims | Evidence it requires | Granted by |
| --- | --- | --- | --- |
| `generated` | the artifacts exist and are byte-stable | the generator's deterministic replay: two runs, one byte string | the machine |
| `internally checked` | the model's own invariants hold on it | the check suite's verdicts at their named tolerance classes (units §3), including completeness (§4) | the machine |
| `independently inspected` | somebody who did not build it agrees it is right | a review record naming the reviewer, the artifacts and the findings, with the reviewer meeting [governance §2](../governance.md)'s independence criterion | a human reviewer |
| `target-imported` | the receiver read it back | an import record: the product, its version, the import settings, what was preserved / approximated / omitted / unsupported | a human or a partner run |
| `physically evaluated` | the artifact survives contact with fabric | a physical record: printed, plotted or cut, measured against the canonical geometry at T5 | a human, with the factory or a partner |
| `human-approved` | a person accepts responsibility for this scope | an approval record bound to the package identity, naming the approver, the scope and the date | a human, never an agent (§7) |

Three rules make the ladder a ladder:

- **A state may not be claimed without every state below it.** `release_state_unearned` names the missing
  rung, because a claim that skips one is a claim about evidence nobody has.
- **A state belongs to a package identity.** A new candidate starts at `generated`; states do not carry
  over, for the same reason approvals do not (§3).
- **A state is not a property of a design, a factory or a product.** It belongs to one package; §6 bounds
  generalization. Sealing-time results stay frozen. Later acceptance/approval records name that exact
  identity externally; advancing the acceptance view never rewrites the manifest.

## 6. Scope, and how it narrows

**One factory's acceptance is evidence for that envelope and never a general certificate.** Every
acceptance record and every approval names its scope, and a scope is a tuple, not a sentence:

| Scope axis | Example |
| --- | --- |
| garment | the reference skirt; a darted bodice with a set-in sleeve |
| material | a named woven, at a declared weight and shrinkage state |
| target system | a named receiver product and version, with its import settings |
| size range | the sizes actually instantiated and checked |
| artifact set | the target tokens and grading carriages actually exported |

- **A claim's scope is the intersection of the evidence behind it.** Two acceptances over overlapping
  scopes support a claim over the overlap and nothing wider; scope narrows automatically and never
  widens by inference.
- **Widening is a new evidence record**, not an edit: a production claim over a garment, material and
  target system nobody tested is `release_scope_widened`, and G7's supported-envelope statement is built
  from these scopes rather than from an impression of them.
- **A production claim names its scope in the same sentence.** "Validated for woven womenswear skirts on
  `<receiver>` `<version>`" is a claim; "validated" is not.

## 7. Human approval, and what an agent may do

**Approval is a human act.** An agent — including this repository's own AI co-users — may inspect,
propose, commit and generate, and it may assemble the evidence an approval needs; it may not approve.

- The detached record's approver names an authenticated human. An agent, service account or vacant
  role cannot approve: `release_approver_not_human`.
- Approval is **deliberate and scoped**: it names the scope it covers (§6), so an approval is never
  broader than the sentence that records it.
- The authority levels themselves — inspect / propose / commit / generate / approve — are command-layer
  concepts specified by the [command layer §7](command-layer.md) and bounded by
  [governance §6](../governance.md); this chapter
  fixes only the release consequence: the top level cannot be held by a machine.
- Where a seat is vacant, an approval does not exist and is not inferred. A package needing the domain
  expert's signature stays unapproved, which is the state [governance §8.1](../governance.md) leaves the
  first G2 golden in.

## 8. The artifact policy matrix

The matrix answers one question: **what does an unresolved value block?** It is consulted for the
`unknown` state only — the other four states have fixed rules, stated below — and its cells are project
decisions, tuned with evidence at G4 as the roadmap directs.

| Unknown affects | PDF preview | DXF/PLT draft | Production release |
| --- | --- | --- | --- |
| a unit or a conversion | `block` | `block` | `block` |
| allowance ownership or width | `badge` | `sidecar` | `block` |
| notch geometry or type | `badge` | `sidecar` | `block` |
| a body measurement or ease | `badge` | `sidecar` | `block` |
| a material property (shrinkage, nap) | `badge` | `badge` | `block` |
| a grade rule or a size designation | `badge` | `sidecar` | `block` |
| a cosmetic label | `badge` | `badge` | `block` |
| a closure or notion count | `badge` | `sidecar` | `block` |

The roadmap publishes this matrix as an *example* of three rows and invites G0 to tune it. The tuning is
recorded rather than silent, so a reader can see which of its rows survived and what they became:

| Roadmap §8.2 row | Realised here as | What the tuning changed |
| --- | --- | --- |
| Units | a unit or a conversion | nothing — `block` in every column, as the example has it |
| Notch geometry | notch geometry or type | the draft column became `sidecar` instead of "default + visible badge", because §8.3 forbids substituting a plausible value for an observation |
| Cosmetic label | a cosmetic label | production became `block` without the "until resolved or human disposition" qualifier, which §8's disposition rule now states once for every row |

The four dispositions are a closed vocabulary:

| Disposition | Meaning |
| --- | --- |
| `permit` | exported with no qualifier — the value is resolved |
| `badge` | exported with a visible badge on the artifact and the assumption carried in the manifest |
| `sidecar` | exported with a provenance sidecar naming the unresolved value and what it would change |
| `block` | not exported until the value is resolved or a recorded human disposition exists |

The rules around the matrix are what make it a contract rather than a table:

- **The other four states are fixed.** `known` is `permit`; `preference` is `permit` with its provenance
  badged; `assumed` is `badge` with the assumption in the manifest; `derived` takes the **strictest**
  disposition of its inputs, so a derived value can never be more exportable than what it was computed
  from.
- **The dependency closure is computed per requested artifact.** An unknown that cannot affect the
  artifact being exported does not block it, and the closure that decided this is recorded with the
  package — an irrelevant unknown blocking an unrelated export is a defect, and so is a relevant one
  not blocking.
- **A disposition is a recorded human decision, not a deletion.** It turns a `block` into a `badge` for a
  named scope, names the human who made it, and leaves the `unknown` in the model. A package whose
  blocked value has no disposition is refused: `release_disposition_missing`.
- **No conservative default exists anywhere in this path** (roadmap §8.3). A cell saying `badge` means
  the artifact carries a visible mark and the manifest carries the gap; it never means a plausible value
  was substituted.

`ArtifactPolicy::evaluate` applies these cells and state rules to one dependency. It returns a
disposition and whether a contributing preference needs a provenance badge. For example, an
unresolved notch requires a sidecar in a draft. If a derived value depends on that notch and
an unresolved unit, the unit blocks it.

`evaluate_artifact_dependencies` takes the roots of a single artifact request and follows the
inputs supplied by its resolver. It records each reachable field once and reports a missing
field or cycle if one affects those roots. A label-only proof can carry a cosmetic badge while
an unrelated DXF unit is open. An artifact that asks for that unit blocks.

The [pinned PDF preview](pdf-output.md#factory-profile-previews) reads its legend units
and fields needed by its profile rules. An unknown legend unit blocks the file. The
page notice marks assumptions and preferences from the accepted scope. The companion
keeps that scope and the selected unit.

For an open allowance that permits preview, the page notice marks the missing cut
contour. The sew drawing and independent drill marks remain available for review.
The companion records the open observation and omitted cut marks. A profile that
requires the observation for all artifacts blocks the preview.

When a named DXF, HPGL or PDF refusal identifies a profile field, the
[API diagnostic](api-and-mcp.md#the-tools-and-what-each-needs) includes its field path.
For example, an open allowance that blocks all artifacts points to
`parameters[seam_allowance_policy].value` in both the PDF preview and
the HPGL draft. The field path and the human-readable reason describe
the same decision.

For open notch geometry that permits preview, the page notice marks omitted notch
strokes. The cut contour and drills remain visible. A known slit or V uses its
recorded dimensions. A preview of the downstream net contour has no cut notches,
so an unrelated notch observation cannot block it.

The logical notch policy receives an explicit sample or production dimensional
context and a separate artifact stage. With a distinct depth declaration, a slit
keeps an unresolved width outside its scope. A V uses the width and applies that
stage's disposition. An open style leaves the dependent dimensions and encoding
outside the scope until a person records the style.

Drawn notch preparation consumes that scope. A permitted open value omits the
mark, a blocking value names the role that needs resolution, and a resolved
value supplies the declared dimensions to the stroke writer.

Open material shrinkage that permits preview keeps the uncompensated drawing and
adds a notice. A recorded pair adjusts the pattern in X and Y before layout and is
recorded in the companion. The PDF scale square remains a fixed physical reference.

`DxfProfileInputs::bind` checks the profile ID, schema version, content version and accepted DXF
target on a typed DXF request. It borrows the declared coordinate unit, DXF version and cut/sew
mapping after checking their kinds. An unknown coordinate unit still has no value and retains its
resolution path, even if the profile offers centimetres. Plotter pens are outside this binding.

`DxfProfileInputs::format_decisions` reports the disposition and resolution path of each bound
field. Open units block under the matrix. The writer also needs a concrete dialect and boundary
layer mapping. For example, an unobserved dialect asks for a human answer, and a selectable
mapping waits for the solver. A recorded assumption requires a badge, and an authored preference
retains its provenance. The [named R12 draft writer](dxf-output.md) enforces these three format
decisions and carries their qualifiers in the artifact and record. The session checks the scoped
scalar candidate before writing. Open notch geometry omits affected strokes. Open allowance
ownership omits the cut boundary and its dependent notch strokes, preserving the sew boundary.
The companion records each omission. A profile's stronger `blocks_all` effect refuses a request
that uses the open field. A recorded shrinkage pair compensates the geometry before writing.

`DxfProfileInputs::check_named_production_policy` applies the production column to the
format, allowance, material and notch declarations used by a supplied named DXF drawing.
It uses the production dimensional roles for bound marks. An open sample notch can coexist
with resolved production dimensions. An open depth used by production blocks the check,
including when the profile offers a default. A net contour leaves its cut notches outside
the check. The method returns a policy record with the production stage and unapproved state.

The native [production check](command-line.md#checking-named-dxf-inputs-for-production)
adds the exact saved profile pin and candidate geometry checks to this same policy.
It reads the saved evidence ledger and includes the profile content digest in the
unapproved record. A staged edition becomes eligible for checking after save.

The native [HPGL check](command-line.md#checking-hpgl-inputs-for-production)
uses the saved pen map, the usable roll width and the geometry used by the
plot. It applies the production column, including to material and allowance,
and reads production notch roles for marks it emits. The
[PDF check](command-line.md#checking-pdf-inputs-for-production) applies production
policy to the used units, allowance, material and notch dimensions on the chosen
true-scale layout. Each native check refuses a drawing with orphaned references
that still need repair. The result includes a file inventory for the checked
output and companion. It records their SHA-256 digests and byte lengths against
their package-relative paths. The companion is the canonical unapproved policy
record with the saved profile digest. Its own entry appears only in the returned
inventory, so the companion bytes can be reproduced from the rest of the result.
For example, the PDF pair uses `artifacts/pattern.pdf` and
`artifacts/pattern.pdf.record.json`. The native check prepares both in memory.

The [browser](browser-capabilities.md#check-a-drafts-production-inputs) and
[desktop](native-desktop.md#check-a-drafts-production-inputs) use the same saved
profile, writer settings and geometry checks. Each review displays blocking
fields or the unapproved result and its file digests.

| API token | Meaning |
| --- | --- |
| `ArtifactPolicy::evaluate` | Determines one dependency's policy for an artifact stage |
| `evaluate_artifact_dependencies` | Evaluates the requested roots and their transitive dependencies |
| `DxfProfileInputs::bind` | Checks the selected profile pin and finds typed DXF format declarations |
| `DxfProfileInputs::format_decisions` | Reports the disposition and any resolution path for each DXF format input |
| `DxfProfileInputs::check_named_production_policy` | Checks the used named DXF profile inputs under production policy |
| `profile_content_sha256` | The checksum of the saved profile's canonical content before any job layer selection |
| `byte_length` | The number of bytes hashed for one member |
| `blocks_all` | A profile effect requiring a value in any artifact that uses the field |

## 9. Diagnostics

| Token | Raised when | Required arguments |
| --- | --- | --- |
| `release_manifest_field_missing` | a manifest field is absent rather than present and unresolved | the field, the package identity |
| `release_target_unsupported` | preflight or preparation asks for a target it cannot carry | the supported targets |
| `release_profile_unsaved` | the selected edition is absent from the saved project | the save requirement |
| `release_notch_context_invalid` | preflight receives a context other than production | the required production context |
| `release_reference_repair` | the drawing still has orphaned references | the carriers requiring repair |
| `release_roll_width_required` | a plotter check lacks a positive usable roll width | the width field and its unit |
| `release_pdf_layout_required` | a PDF check lacks a supported paper layout | the layout choices |
| `release_policy_record_invalid` | a checked writer fails to provide a readable policy object | the record and parsing reason |
| `release_size_scope_invalid` | a native size declaration or override cannot be bound to the drawing | the invalid declaration and its reason |
| `release_ease_scope_invalid` | a native ease declaration disagrees with the body inputs, evaluated garment POM or compression declaration | the ease mapping and reason |
| `release_material_scope_invalid` | a native material declaration or assignment is malformed or names a missing piece or material | the field and the reason |
| `release_cut_scope_invalid` | a native cut instruction is malformed or disagrees with the current piece or boundary | the field and the reason |
| `release_sewing_scope_invalid` | a sewing span or fused attachment cannot account for the drawn pieces | the piece or span and the reason |
| `release_notions_scope_invalid` | a notion count or kind disagrees with the available closure placements | the closure name and the reason |
| `release_identity_changed` | an approval is offered for a candidate whose identity is not the approved one | both identities, the fields that differ |
| `release_incomplete` | a completeness check of §4 fails | the check, what is missing, what declared it |
| `release_artifact_request_invalid` | an artifact list is empty or malformed, or mixes list and single-request settings | the list or item and its required shape |
| `release_member_collision` | two requests would write the same package member | the repeated target or member path |
| `release_replay_mismatch` | the candidate's two production renders differ | the member inventory to compare |
| `release_package_conflict` | files already occupy the candidate identity with different contents | the candidate directory and reason |
| `release_state_unearned` | an acceptance state is claimed without a rung below it | the state claimed, the rung missing, the evidence owed |
| `release_scope_widened` | a claim's scope exceeds the intersection of its evidence | the claim, the evidence scopes, the axis that widened |
| `release_approver_not_human` | the approver field is not a human identity | the field's value, the authority level it would need |
| `release_unknown_blocking` | an `unknown` in the dependency closure maps to `block` | the value, its owner, the artifact, the cell |
| `release_disposition_missing` | a blocked value has no recorded human disposition | the value, the artifact, the seat that owes it |

A diagnostic is structured, names what was asked for and what to do instead, and is never accompanied by
a partial package ([envelope §10](feature-matrix.md)).

## 10. Verification status of the claims in this chapter

- The native suites exercise all 24 matrix cells, reachable policy inputs, and
  refusal and staging for each supported target. The reference skirt's one-sheet
  A0 candidate reproduced its manifest and exact file pair in two fresh project
  directories under different time zones. The candidate is internally checked
  and unapproved. [Reference replay](reference-skirt.md#prepare-the-complete-reference-pdf-candidate)
- The census compares fields, ladder and policy vocabulary with roadmap9/8.2 and guards D239's declared placement.
  Original list-only receipt: `docs/history/stitchcad-devnotes-part484.md`; C7 checks the skeleton, not runtime hashing/authentication.
- **The policy matrix's cells, the four dispositions, the diagnostics, the scope axes and every rule in
  §3–§8 are project decisions**, reasoned with the alternative each rejected in
  `docs/decisions/decision_release-package-identity-and-scope.md`. The roadmap publishes the matrix as an
  *example* to be tuned at G0/G4;
  this chapter tunes it, and the tuning is revisited at G4 against evidence from the Profile Editor and
  the factory pilot. Where a cell here is stricter than the roadmap's example — notch geometry in a draft
  export is `sidecar` rather than a badged default — the reason is §8.3: a default substituted for an
  observation is forbidden, so the draft carries the gap beside the artifact instead of inside it.
- **Nothing in this chapter is `assumed` or `unknown` on a domain question.** The matrix's cells are
  engineering dispositions over states the ontology already declares; the domain questions that would
  change them (what a factory actually tolerates) belong to the vacant domain expert seat
  ([governance §8.1](../governance.md)) and arrive at G4 as evidence, not as a guess recorded here.
- **The independence criterion for `independently inspected`, the two-step approval for anything that
  alters exported bytes, and the acting-authority limits are governance's**, cited where they bind. This
  chapter owns the package and the ladder; governance owns who may stand on it.

## 11. What must be true in tests

- A candidate's identity changes when any artifact byte, any input revision or any manifest field
  changes, and does not change when a non-canonical detail (a comment, a key order) does.
- An approval offered for a stale identity is refused naming both identities and the fields that differ;
  a stale approval is still readable as a record.
- Every §4 completeness check fails for the right reason on a deliberately broken package: a missing
  piece, a size nobody claimed, an absent `.rul` where the carriage needs one, a piece with no span and
  no declared attachment, a closure with no notion.
- A state claimed without the rung below it is refused, and the six states are earned in order on the
  reference fixture as it moves through G2's harness.
- A scope widens only by a new evidence record; two overlapping acceptances produce a claim over the
  intersection and refuse the union.
- An approval record whose approver is not an authenticated human is invalid.
- The policy matrix is consulted only for `unknown`, the dependency closure is recorded with the
  package, and an irrelevant unknown does not block an unrelated export while a relevant one does.
- A `derived` value takes the strictest disposition of its inputs, so no derivation launders a `block`
  into a `badge`.
