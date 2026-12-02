# G4-PROFILES: Factory Profiles & the uncertainty workflow (roadmap gate G4)

## Metadata

- Tree ID: `G4-PROFILES`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 gate **G4 — Profiles & uncertainty workflow** (sources: §6
  constraint machinery, §7.5 HPGL, §7.6 i18n copy, §8 Factory Profiles, §2.8 no-code by design,
  §12 domain review)
- Created: `2026-09-29`
- Owner: repo-local workflow

## Current dependency alignment —0456

- [x] ROOT CAUSE: scope0456 reported separate source owners and selected-only ResolveProfile, rc=0.
- [x] ADDRESSED: route0456 scheduled .1.resource-admission before handler exposure, rc=0.
- [x] NO REGRESSION: native scope0456 confirmed unchanged ResolveProfile, rc=0.

## Goal

A sewing expert can create a versioned, typed Factory Profile without writing JSON. Unresolved facts
govern exports visibly. The CSP solver explains its decisions by field and has an independent oracle.
HPGL joins DXF and PDF with a real-plotter reference.

## Entry criteria

- `G3-GRADING` closed (profiles parameterise a graded, exported garment; without both instantiation
  paths there is nothing for a profile to govern).
- `G0-CONTRACT.8`/`.10` (license, dialects) and the §8.2 policy matrix tuned at G0.

## Non-Goals

- Shipped editor UX (G5), receiver validation and pilots (G6).
- Profile-wide verification badges. Evidence applies per claim.

## Acceptance Criteria (gate G4 exit, clause by clause)

| Roadmap G4 exit clause | Leaf |
| --- | --- |
| typed constraint AST + CSP solving with explained unsat mapped to fields (custom solver) | `.2`, `.3` |
| differential-oracle campaign green | `.4` |
| minimal guided Profile Editor (CLI interview or single-page form over sc-api), not the app editor | `.9` |
| artifact policy matrix (§8.2) enforced | `.7` |
| per-claim evidence store with supersession | `.6` |
| profile composition precedence | `.8` |
| HPGL writer + known-good real-plotter fixture in `conformance/` | `.10` |
| private-vs-public profile paths working | `.11` |
| usability gate: a non-programmer sewing expert creates a profile unaided in one session | `.12` |

## Task Tree

- ID: `G4-PROFILES`
  Status: `active`
  Goal: profiles, uncertainty and their export consequences are one enforced mechanism.
  Children: `.1` … `.14`

- ID: `G4-PROFILES.1`
  Status: `done`
  Goal: `sc-profiles` reads the typed §8 schema, evidence, effects and stages, with separate versions.
  Acceptance: the §8 example round-trips; unknown parameters and dangling citations name their
  fields; content version follows content changes. Resource admission remains tracked below.
  Commit: `STITCHCAD-G1-1027`

  - [x] ROOT CAUSE (WHY + WHERE): `ROADMAP.md:260` names `sc-profiles/`; the crate was absent, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 12 passed, 25 field-linked refusals,
    exact example bytes, rc=0.
  - [x] NO REGRESSION: affected crate tests, workspace Clippy, format, doctests, book and gauge rc=0.

- ID: `G4-PROFILES.1.resource-admission`
  Status: `pending`
  Hold: P1 for untrusted input. The 2026-11-06 product ruling defers it until feedback or feature
  completion. It does not gate `.1`, `.9` or `.13` in the interim.
  Goal: bound actual pins, intents, evidence, labels and candidate payloads using their contracts.
  Complement G1.9 transport bounds and retained-model limits.
  Acceptance: inclusive/excess and cumulative source-field/owner/index refusals precede costly decode/
  clone/validation/application; Unknown/Derived stay unread, first refusal/progress/authority/atomicity
  remain intact. All borrowed/owned payloads and logical versus allocator/time bounds are explicit.
  ROUTING EVIDENCE: G1 actual DesignSources/Garment/Mtm definitions retain measurement/set, common/
  observation/chart fields; standalone SizeSetResolutionIntent owns transformation declarations,
  Known evidence and LabelMapping vectors. Native scoped source schema output0456 rc=0.

- ID: `G4-PROFILES.2`
  Status: `done`
  Goal: the typed constraint AST (§6.2) — versioned, stable rule ids, units, scope, hard/soft status,
  provenance, diagnostic templates, and the pretty-printer that renders explanations as sentences.
  Acceptance: no free-string constraints exist in the schema; each AST node round-trips through
  canonical serialization; a pretty-printed explanation names the factory-visible field, not an
  internal symbol.
  Verification: versioned AST and explanation cases pass focused schema and lint checks.
  Commit: STITCHCAD-G1-1040, STITCHCAD-G1-1041.

- ID: `G4-PROFILES.2.syntax`
  Status: `done`
  Goal: canonical typed profile rules and the original empty-list digest. D421 in PLANNING-evidence.md.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n profile_constraints_unread e25c28e4 -- crates/sc-profiles/src/schema.rs`
    finds the blanket refusal, rc=0. The generated roadmap example was tracked.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 15 passed, rc=0. Eight AST kinds,
    eight field-linked refusals and the 28/29 nesting boundary.
  - [x] NO REGRESSION: fixed example digest regenerated from the roadmap. Clippy and book rc=0.
  Commit: STITCHCAD-G1-1040.

- ID: `G4-PROFILES.2.explanations`
  Status: `done`
  Goal: render labelled rule templates without assigning unknown facts.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'fn sentence' 4e3992e6 -- crates/sc-constraints/src/render.rs`
    finds the solver-private renderer, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 16 passed, rc=0. Unknown and
    known units, width label, and missing rules or fields.
  - [x] NO REGRESSION: unchanged profile digest. Clippy and book rc=0.
  Commit: STITCHCAD-G1-1041.

- ID: `G4-PROFILES.3`
  Status: `done`
  Goal: deterministic §6.1 solving, field-linked conflicts and bounded geometry retries.
  Verification: .3.solve and .3.candidates. Geometry belongs to .5.
  Commit: STITCHCAD-G1-1042, STITCHCAD-G1-1043.

- ID: `G4-PROFILES.3.solve`
  Status: `done`
  Goal: solve applicable profile rules over authored scalar domains.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'pub fn solve' 810aa940 -- crates/sc-constraints/src/solve.rs`
    finds the then-unbound solve entry, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 20 passed, rc=0. Four outcomes,
    DXF/PDF scopes, field-linked explanations, exact overflow and open numeric facts.
  - [x] NO REGRESSION: repeat calls agree, profile digest fixed, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1042.

- ID: `G4-PROFILES.3.candidates`
  Status: `done`
  Goal: bounded candidate retries preserve the discrete verdict and field-linked rejections.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'problem.solve' f1816523 -- crates/sc-profiles`
    shows one discrete solve and no candidate rejection path, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 23 passed, rc=0. Supplied width
    check retries; exhaustion and both budgets preserve feasibility. Open facts stay open.
  - [x] NO REGRESSION: Clippy and book rc=0.
  Commit: STITCHCAD-G1-1043.

- ID: `G4-PROFILES.4`
  Status: `in_progress`
  Goal: seeded §6.1 comparison with dev-only Z3 and a watched failing propagation control.
  Acceptance: current hosted verdict and no Z3 dependency in shipped builds.

- ID: `G4-PROFILES.4.control`
  Status: `done`
  Goal: isolate a propagation mutation and watch the enumeration campaign fail in CI.
  - [x] ROOT CAUSE (WHY + WHERE): `rg -n 'Tri::False => return Ok\(false\)' crates/sc-constraints/src/solve.rs`
    finds the mutation point at line 422, rc=0.
  - [x] ADDRESSED: `python3 -I -B docs/tasks/artifacts/constraint_oracle/prove_propagation_control.py`
    baseline 4,000 seeds pass; mutant false feasibility seed 3, mutant rc=101, probe rc=0.
    Existing Z3 corpus passed at 6be42a2f in hosted run 42477163231.
  - [x] NO REGRESSION: both modes list only sc-constraints in `cargo tree -e all`, rc=0.
    The original source stays byte-identical. Book rc=0.
  Commit: STITCHCAD-G1-1044.

- ID: `G4-PROFILES.4.hosted`
  Status: `pending`
  Goal: observe the current hosted differential oracle and watched mutation control together.
  Order: run after the next authorized push, following the full gate and SPINE.24 proof migrations.

- ID: `G4-PROFILES.5`
  Status: `in_progress`
  Goal: §6.1 profile-linked continuity, knife radius, cut intersection and fabric-width checks.
  Session preparation is tested. Physical export still depends on .7 and .13.

- ID: `G4-PROFILES.5.width`
  Status: `done`
  Goal: share across-grain width with grading (D422).
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'fn across_grain' -e 'mut check: impl FnMut' 38c595be -- crates/sc-cli/src/draft/extremes.rs crates/sc-profiles/src/schema/candidates.rs`
    finds isolated width measurement and candidate callback, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 24 passed, rc=0. Rotated 1520 mm offset
    rejects limits of 1000 and 1519.9999 mm. Missing grain names its field.
  - [x] NO REGRESSION: `cargo test -p sc-cli --test extremes`, 7 passed, rc=0. Clippy and book rc=0.
  Commit: STITCHCAD-G1-1045.

- ID: `G4-PROFILES.5.boundaries`
  Status: `done`
  Goal: field-linked continuity and intersection diagnostics (D423).
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'fn crossings_of' 43e1fb31 -- crates/sc-geometry`
    finds the private crossing test, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 25 passed, rc=0. Gaps, crossings,
    overlaps and non-neighbour touches retain the profile field.
  - [x] NO REGRESSION: offset tight-scoop recovery, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1046.

- ID: `G4-PROFILES.5.radius`
  Status: `done`
  Goal: check a selected minimum knife radius with grading's bend measurement.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'fn tightest_bend' -e 'const CURVE_TURN' -e 'pub const PARAMETERS' 1082368c -- crates/sc-cli/src/draft/extremes.rs crates/sc-profiles/src/registry.rs`
    finds the grade-local estimate and registry without a bound, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 26 passed, rc=0. A 5 mm bend rejects 6 mm
    and accepts 5 mm. Sharp corners, absent limit and schema round trip pass.
  - [x] NO REGRESSION: `cargo test -p sc-cli --test extremes`, 7 passed, rc=0. Digest and book rc=0.
  Commit: STITCHCAD-G1-1047.

- ID: `G4-PROFILES.5.radius.provenance`
  Status: `done`
  Goal: retain circular bend radii after offsetting (D424 in PLANNING-evidence.md).
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'const CORNER_TURN' -e 'pub fn swallowed_edges' 90099217 -- crates/sc-artifacts/src/pattern.rs crates/sc-geometry/src/offset.rs`
    finds the sampled cutoff and missing offset radius, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 27 passed, rc=0. At identical cut
    vertices and 5 mm limit, the arc rejects and a line-only source passes.
  - [x] NO REGRESSION: circle and tight-scoop `cargo test -p sc-geometry --test offset` filters,
    Clippy and book rc=0.
  Commit: STITCHCAD-G1-1048.

- ID: `G4-PROFILES.5.radius.cubic`
  Status: `done`
  Goal: check source cubic bends before coarse flattening (D424).
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'check_knife_radius(solution' -e 'minimum_circular_radius' b7ecc9f9 -- crates/sc-cli/src/draft.rs crates/sc-geometry/src/offset.rs` returns the sampled and arc paths, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 28 passed, rc=0.
    A 3 mm interior radius grows to 5 mm with allowance. Line-only corners pass.
  - [x] NO REGRESSION: `cargo test -p sc-cli --test profile_draft`, 3 passed, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1050.

- ID: `G4-PROFILES.5.pipeline`
  Status: `done`
  Goal: rerun the session drawing per candidate. Export follows in .7 and .13.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub fn draft' -e 'pub fn check_candidates' a79638d2 -- crates/sc-cli/src/draft.rs crates/sc-profiles/src/schema/candidates.rs`
    finds the then-separate draft and solver entry points, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test profile_draft`, 2 passed, rc=0. The skirt rejects 1 mm,
    accepts 1520 mm and preserves the session. Generate required.
  - [x] NO REGRESSION: `cargo test -p sc-cli --test extremes what_holds_at_the_extremes_and_what_does_not_is_what_the_book_says`, 1 passed, rc=0.
    Book, vocabulary and focused Clippy checks pass, rc=0.
  Commit: STITCHCAD-G1-1049.

- ID: `G4-PROFILES.6`
  Status: `done`
  Goal: §8.1 immutable evidence history and exact claim badges.

- ID: `G4-PROFILES.6.records`
  Status: `done`
  Goal: exact immutable observation records.
  ROUTING EVIDENCE: M7 rejected the rendered anchor as a file, D425 under G0-CONTRACT.4.link-fragments.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'evidence: &BTreeSet' 8cf028b6 -- crates/sc-profiles/src/schema.rs` returns the ID-only interface, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test evidence --test schema`, 31 passed, rc=0.
    Exact scope, immutability and predecessor link tested.
  - [x] NO REGRESSION: schema examples, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1051.

- ID: `G4-PROFILES.6.ledger`
  Status: `done`
  Goal: append observations, replacements and withdrawals.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub fn supersedes' -e 'pub fn to_value' 7b627ba6 -- crates/sc-profiles/src/schema/evidence.rs` returns the standalone codec, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test evidence --test schema`, 34 passed, rc=0.
    Save/reopen preserves records and scope-specific badges.
  - [x] NO REGRESSION: rewrite refusal, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1052.

- ID: `G4-PROFILES.6.links`
  Status: `done`
  Goal: validate profile references against exact ledger claims.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub fn read(' -e 'pub fn observation' b9fed5c5 -- crates/sc-profiles/src/schema.rs crates/sc-profiles/src/schema/evidence/ledger.rs` returns the separate ID reader and ledger lookup, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test evidence --test schema`, 36 passed, rc=0.
    Historical claims preserve the observed version; scope mismatches refuse.
  - [x] NO REGRESSION: schema fixtures, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1053.

- ID: `G4-PROFILES.7`
  Status: `in_progress`
  Goal: enforce release §8 per requested artifact without substituting defaults.
  Acceptance: exercise all matrix cells, prove an unrelated unknown does not block, report
  the blocked field and resolution path, and validate symbolic field kinds before physical export.

- ID: `G4-PROFILES.7.effects`
  Status: `done`
  Goal: implement release §8 dispositions.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'A handler must traverse' 26a160fa -- crates/sc-core/src/command/query.rs`, declarative query, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-core --test artifact_policy`, 2 passed, all 24 cells and states, rc=0.
  - [x] NO REGRESSION: Clippy and book rc=0.
  Commit: STITCHCAD-G1-1054.

- ID: `G4-PROFILES.7.closure`
  Status: `done`
  Goal: evaluate one artifact's dependency closure.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'A handler must traverse' 6ad4ec99 -- crates/sc-core/src/command/query.rs` returns the query contract, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-core --test artifact_policy`, 4 passed, rc=0.
    Unrelated units, cycles and missing inputs stay scoped.
  - [x] NO REGRESSION: matrix, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1055.

- ID: `G4-PROFILES.7.bindings`
  Status: `done`
  Goal: bind exact DXF profile pins and format kinds.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub const fn selected_profile' -e 'pub fn from_value' 3547d55e -- crates/sc-core/src/command/artifact.rs crates/sc-profiles/src/schema.rs` locates detached request and profile entry points, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 3 passed, rc=0. Exact pin, target,
    unique field kinds, open units and scoped pens.
  - [x] NO REGRESSION: Clippy and book rc=0.
  Commit: STITCHCAD-G1-1056.

- ID: `G4-PROFILES.7.dxf-policy`
  Status: `done`
  Goal: report DXF format policy and resolution paths.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub fn bind' -e 'pub const fn units' 03448552 -- crates/sc-cli/src/artifact_profile.rs` locates declarations without decisions, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 5 passed, rc=0. Open values block;
    recorded assumptions and preferences retain provenance. Pens stay out of scope.
  - [x] NO REGRESSION: Clippy and book rc=0.
  Commit: STITCHCAD-G1-1057.

- ID: `G4-PROFILES.7.dxf-writer`
  Status: `done`
  Goal: apply and record R12 format settings.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub fn format_decisions' -e 'pub fn write_dxf(' d0ed38c8 -- crates/sc-cli/src/artifact_profile.rs crates/sc-artifacts/src/dxf.rs` locates detached policy and writer entry points, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 7 passed, rc=0. Notices, provenance
    and refusals for open units, centimetres and incompatible dialect.
  - [x] NO REGRESSION: `cargo test -p sc-artifacts --test dxf`, 8 passed, rc=0. Book and Clippy rc=0.
  D426 resolved in the DXF chapter. The single-size writer declares all six layers.
  Commit: STITCHCAD-G1-1058.

- ID: `G4-PROFILES.7.constraint-scope`
  Status: `done`
  Goal: scope candidate solving to the requested artifact.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'for parameter in &self.parameters' -e 'solution.open_facts.is_empty()' d90af9aa -- crates/sc-profiles/src/schema/solver.rs crates/sc-profiles/src/schema/candidates.rs` finds whole-profile admission and its stop, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 30 passed, rc=0. PDF retries preserve
    active rule inputs without displaying unrelated values as solved.
  - [x] NO REGRESSION: whole-profile cases, digest, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1059.

- ID: `G4-PROFILES.7.dxf-session`
  Status: `done`
  Goal: write a scoped session draft and record.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'set_file(path, bytes)' -e 'let beside = sc_store::FilePath::new' 95cf266f -- crates/sc-cli/src/session.rs` finds detached export and late companion validation, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 10 passed, rc=0. Pinned retry,
    save/reopen, open unit and atomic path refusal (D427).
  - [x] NO REGRESSION: `cargo test -p sc-cli --test profile_draft`, 3 passed, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1060.

- ID: `G4-PROFILES.7.notch-policy`
  Status: `done`
  Goal: apply named-draft policy to open notches.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'MarkKind::VNotch | MarkKind::SlitNotch' -e 'factory_candidate_fields' 7cf06236 -- crates/sc-artifacts/src/dxf.rs crates/sc-cli/src/artifact_profile.rs` finds unconditional strokes and scalar-only records, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 12 passed, rc=0. Exact omission
    counts, drills retained, blocks scoped to affected drawings.
  - [x] NO REGRESSION: 8 writer tests, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1061.

- ID: `G4-PROFILES.7.allowance-policy`
  Status: `done`
  Goal: apply the draft policy to open allowance ownership and retain the available semantic line.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'included_in_contour' -e 'polyline(out, "CUT"' c924ded6 -- crates/sc-artifacts/src/dxf.rs` finds a fixed allowance axis and unconditional boundary output, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 14 passed, rc=0. Both mappings
    retain the sew boundary, record the missing cut and dependent notches, and honor explicit block.
  - [x] NO REGRESSION: 8 named writer tests, Clippy and book pass, rc=0.
  Commit: STITCHCAD-G1-1062.

- ID: `G4-PROFILES.8`
  Status: `pending`
  Goal: profile composition and precedence (§8.1) — hard restrictions > factory overrides >
  preferences > defaults, with conflicts visible rather than silently resolved.
  Acceptance: a conflict between two layers is reported with both sources; precedence is a tested
  property over generated layer combinations; the resolved value carries its provenance layer.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.9`
  Status: `pending`
  Goal: the minimal guided Profile Editor (§2.8, G4 exit) — a CLI interview or a single-page form over
  `sc-api` that produces the typed AST; plain-language questions; machine tokens never rendered raw;
  strings externalised per the i18n architecture chosen at G0.
  Acceptance: a user never types JSON or a constraint expression; every question maps to a parameter
  and its diagnostic template; the editor writes through the same commands the API exposes (no private
  mutation path).
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.10`
  Status: `pending`
  Goal: the HPGL/PLT writer (§7.5) — plotter-unit scale (1016 units/inch), `IP`/`SC` calibration,
  pen-per-function mapping, `LB` labels with size/qty, path optimization, notch-as-geometry vs tool
  commands — plus a known-good real-plotter `.plt` fixture committed to `conformance/`.
  Acceptance: the fixture's provenance (plotter model, settings, who produced it) is recorded; our
  output is compared against it semantically and byte-wise where the format allows; pen mapping comes
  from the profile, and an `assumed` pen map is badged as such.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.11`
  Status: `pending`
  Goal: private-vs-public profile paths (§8.1, §12) — profiles private by default; sharing is an
  explicit action with a preview of exactly what leaves the machine; the sanitized public subset is a
  separate, reviewed artifact.
  Acceptance: a share preview lists every field that will be published; no customer measurement, body
  scan or commercial secret can reach a public artifact (asserted by a redaction test over the
  diagnostics/telemetry path as well); contribution requires the two-step domain + maintainer review.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.12`
  Status: `pending`
  Goal: the usability gate (G4 exit) — a non-programmer sewing expert creates a profile unaided in one
  session, with the terminology feedback recorded and fed back into the glossary and editor copy.
  Acceptance: the session is observed, not simulated; every point of confusion is logged as a defect
  with an owner (glossary entry, editor copy, or diagnostic template); the gate is re-run after the
  fixes rather than waived.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.13`
  Status: `in_progress`
  Goal: profile-driven transformations applied at their declared stage — shrinkage
  (`post_grade_pre_export`), cut/sew line swap as a named export mapping, seam-allowance
  included-in-contour vs generated-downstream, notch physical representation and encoding.
  Acceptance: each transformation is asserted at its stage by a test that would fail if it moved;
  the cut/sew swap never inverts semantic meaning (a swap changes the mapping, not the object);
  allowance policy resolution is per Factory Profile as §3.1 requires.
  Dependency: .1.resource-admission completes before profile transformation handler activation.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.13.allowance`
  Status: `done`
  Goal: apply the selected resolved allowance policy to named draft output.
  - [x] ROOT CAUSE (WHY + WHERE): D428, `cargo test -p sc-cli --test artifact_profile a_profile_can_leave_allowance_generation_downstream` reported `included_in_contour` for saved `excluded`, rc=101 before the fix. Reader input had no resolved writer mode.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 17 passed, rc=0. The draft uses the
    selected mode and reports a hard mapping conflict or retried preference. Unused notches stay open.
  - [x] NO REGRESSION: 8 named writer tests, Clippy, book and vocabularies pass, rc=0.
  Commit: STITCHCAD-G1-1063.

- ID: `G4-PROFILES.13.notch`
  Status: `done`
  Goal: apply the resolved slit depth at export and refuse shapes lacking a physical representation.
  - [x] ROOT CAUSE (WHY + WHERE): D429, `cargo test -p sc-cli --test artifact_profile a_profile_replaces_authored_slit_depth_at_export` measured ten 5 mm strokes against the profile's 6.25 mm, rc=101 before the fix. The writer received only the authored stroke.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 20 passed, rc=0. Applied depth,
    retained profile value and refused missing directions, unsupported shapes and zero depth.
  - [x] NO REGRESSION: 8 legacy DXF tests, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1064.

- ID: `G4-PROFILES.13.notch-width`
  Status: `pending`
  Goal: add explicit notch width and render a named V draft without inferring width from sample data.

- ID: `G4-PROFILES.14`
  Status: `pending`
  Goal: G4 exit review — every clause cited against evidence, the profile schema and policy matrix
  published in the book, the frontier handed to `G5-SHELLS`.
  Acceptance: each clause `met` with a re-runnable check or `not met` with a named blocker.
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G4-PROFILES.13.notch-width` | `pending` | render V with explicit width and depth |
| 2 | `G4-PROFILES.4.hosted` | `pending` | current Z3 and mutation verdict after the next authorized push |

## Decisions

- `2026-09-29`: the usability gate (`.12`) is a leaf with a re-run condition, not a milestone note.
  The roadmap calls early expert feedback on terminology "a feature, not a delay"; a feature gets a
  deliverable and a verdict.
- `2026-09-29`: `.4` keeps Z3 out of every shipped artifact and proves it by dependency census rather
  than by intention, because a dev-only oracle that leaks into a release is a licensing defect
  (ADR-0001) and a WASM-size defect (§7.3) at once.

## Open Questions

- CLI interview vs single-page form for `.9`: the gate permits either. Decided at gate entry on
  whether `sc-api` and the dev shell are far enough along to host a form; the CLI interview is the
  fallback that cannot be blocked.
- Who the "non-programmer sewing expert" is (`.12`) depends on the governance roles named at
  `G0-CONTRACT.14`; if unnamed by gate entry, the leaf records the blocker instead of substituting a
  developer.

## Blockers

- `.12` needs a real domain expert (director's network / governance roles). Tracked, not assumed.

## Acceptance Checklist

Filled per leaf, in a `### <leaf-id>` subsection added by the same commit as the work, and
mechanically required to be fresh in that commit by leaf `SPINE.8`; a tree file carries no unticked
placeholder boxes (defect D15, measured by the `SPINE.7` probe).

### `G1-SLICE.3c.3a` — dependency alignment for `.7` (D58 only)

- [x] **ROOT CAUSE (WHY + WHERE)** — `.7` retained the old notch default after G0 tuning.
  `bash docs/tasks/artifacts/release_contract/run_release_contract_census.sh`, 8 rows, rc=0.
- [x] **ADDRESSED** — required symbolic declarations and kinds before export. The census and
  `cargo test -p sc-core --test notch_contract` passed, 7 tests, rc=0. G1 exposed `DeferredToG4`.
- [x] **NO REGRESSION** — `make check`, `make wasm`, `make book`, release and feature censuses
  passed, rc=0. D58, the G1 binding decision and ontology examples record the alignment.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-09-29` | tree seeded | `scripts/check_doctrines.sh` | `=== all doctrines green ===`, `rc=0` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| tree seed | `STITCHCAD-PLANNING-0002 (leaf PLANNING.2)` | created by the seeding leaf |
| `.1` … `.14` | `pending` | — |

## Changelog

- `2026-09-29`: Tree created by `PLANNING.2` with 14 leaves mapped to the G4 exit clauses.

- `2026-10-01`: `G1-SLICE.3c.3a` corrects `.7`'s contradictory no-default acceptance (D58).
  All G4 implementation leaves stay pending; the dependency checklist records this limited change.
