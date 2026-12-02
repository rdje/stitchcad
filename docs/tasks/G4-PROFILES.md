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

- [x] ROOT CAUSE: python3 -I -B scope0456 prints current source-owner fields2/3/2 versus separate
  transformation/evidence/label vectors and selected-only ResolveProfile schema rc=0; different owners.
- [x] ADDRESSED: python3 -I -B route0456 prints pending/P1 G4-PROFILES.1.resource-admission and
  dependency before schema/editor/transform exposure rc=0. This schedules admission before activation.
- [x] NO REGRESSION: git diff --quiet HEAD -- crates/sc-core rc=0; native scope0456 confirms current
  ResolveProfile schema unchanged rc=0. G4 implementation leaves remain pending; no profile policy executes.

## Goal

The signoff loop becomes the product: a **Factory Profile** is a versioned, typed, evidence-bearing
object that a sewing expert can create without writing JSON; unknown facts stay unknown and visibly
govern what may be exported; the custom CSP solver resolves profile parameters with explanations
mapped to fields, and a differential-oracle campaign backs its verdicts; and HPGL joins DXF/PDF with
a known-good real-plotter fixture.

## Entry criteria

- `G3-GRADING` closed (profiles parameterise a graded, exported garment; without both instantiation
  paths there is nothing for a profile to govern).
- `G0-CONTRACT.8`/`.10` (license, dialects) and the §8.2 policy matrix tuned at G0.

## Non-Goals

- The full application Profile Editor and the shipped UX (G5) — this tree delivers the *minimal*
  guided editor the gate names (CLI interview or single-page form over `sc-api`).
- Real import-filter validation against factory products, the factory pilot loop and the
  rejection-reason taxonomy (G6).
- Any general "verified factory" badge: evidence is scoped per claim (§8.1), and this tree is where
  that rule becomes code.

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
  Goal: `sc-profiles` — the Factory Profile schema v2 (§8): parameters with type, domain, value or
  default, state (known / assumed / unknown), evidence refs, artifact effect, transformation stage;
  schema version distinct from content version; validation that rejects unresolved identifiers.
  Acceptance: the §8 example profile validates; an unknown parameter name or dangling evidence ref is
  a validation error naming the field; a profile's content version changes only when its content does.
  Dependency: .1.resource-admission binds actual variable input before schema/API/editor exposure. On hold with it.
  Verification: `done` — the roadmap's own example block is read out of ROADMAP.md,validates and equals the fixture byte for byte.
  Commit: `STITCHCAD-G1-1027`

  - [x] ROOT CAUSE (WHY + WHERE): WHY nothing could say what a factory accepts: G4-01 row says "not a profile" and no crate existed.
    WHERE `ROADMAP.md:260` names `sc-profiles/`;`ls crates | grep -c sc-profiles` printed 0 before this rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema` prints 12 passed: 25 mistakes each refused by code and field,the example equal to its fixture rc=0.
  - [x] NO REGRESSION: `cargo test -p sc-units -p sc-geometry -p sc-artifacts -p sc-grading -p sc-profiles -p sc-constraints -p sc-cli -p sc-api -p sc-mcp -p sc-viewer --no-fail-fast` rc=0;`clippy --workspace --all-targets -- -D warnings` rc=0;`fmt --check` rc=0;doctests rc=0;`scripts/check_book_censuses.sh` rc=0;`scripts/gauge.sh --checks` rc=0.
    No export path reads a profile,so no output changed.

- ID: `G4-PROFILES.1.resource-admission`
  Status: `pending`
  Hold: on hold by the director's ruling of 2026-11-06 on input checks,`docs/decisions/decision_product-work-takes-the-frontier.md`. It comes back on feedback from users or at feature complete,and until then it does not gate `.1`,`.9` or `.13`.
  Goal: before exposing profile schema/API/editor/transform handlers to untrusted variable input,
  install explicit finite admission over actual pins, resolution-intent declarations, evidence vectors,
  label mappings/text and candidate payloads. Derive all owned dimensions from actual contracts;
  complement G1.9 raw transport bounds and G1 retained-model limits without guessed defaults.
  Priority: P1 prerequisite to profile input/handler activation, including .1/.9/.13; no current G4
  execution or resource implementation is claimed by this scheduled dependency.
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
  Goal: round-trip versioned kernel rules through Factory Profile files.
  Acceptance: preserve the empty-list format and digest. Check all AST node kinds, rule identity,
    scope, status, provenance, templates, typed operands and declared field references.
  D421: the schema tests consume a generated copy of the roadmap example. Retire that file after
    proving the canonical digest and keep the roadmap and its test reader as the source.
  Paths: crates/sc-profiles/src/,crates/sc-profiles/tests/schema.rs,docs/book/src/spec/factory-profiles.md,
    conformance/profiles/acme-cmt-pt/profile.json,.gitignore.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n profile_constraints_unread e25c28e4 -- crates/sc-profiles/src/schema.rs`
    identifies the old blanket refusal, rc=0. The output path for the roadmap example was tracked.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema` passed 15 tests, rc=0.
    All eight expression kinds serialize to the expected canonical objects. Eight malformed rules
    identify their fields, and the 28/29-level boundary is checked.
  - [x] NO REGRESSION: the roadmap example still matches its recorded SHA-256 without a generated
    fixture. Clippy with warnings denied and the mdBook build both passed, rc=0.
  Commit: STITCHCAD-G1-1040.

- ID: `G4-PROFILES.2.explanations`
  Status: `done`
  Goal: render profile rule templates with factory field labels and values.
  Acceptance: preserve unknown facts and scope the explanation to the profile fields it names.
  Paths: crates/sc-profiles/src/,crates/sc-profiles/tests/schema.rs,docs/book/src/spec/factory-profiles.md.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n 'fn sentence' 4e3992e6 -- crates/sc-constraints/src/render.rs`
    locates the solver-private renderer, rc=0. Profiles needed a preview using their own recorded values.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema` passed 16 tests, rc=0.
    The new test renders unknown units and then observed centimetres, with the maximum width in mm.
    Missing rule IDs and removed fields produce no explanation.
  - [x] NO REGRESSION: rendering preserves the profile digest. Clippy, the mdBook build and its
    vocabulary checks passed, rc=0.
  Commit: STITCHCAD-G1-1041.

- ID: `G4-PROFILES.3`
  Status: `done`
  Goal: production CSP solving over profiles (§6.1) — deterministic finite-domain propagation and
  search resolving profile parameters, with the four distinguished outcomes and unsat cores mapped
  to profile fields; bounded backtracking when a discrete-feasible candidate fails geometric
  verification.
  Acceptance: an unsatisfiable profile yields an explanation naming the conflicting fields and rules;
  repeated runs give identical results; the rejected-*candidate* case is distinguished from
  whole-space infeasibility in the diagnostic type.
  Verification: focused tests cover scoped solving, fourth outcome, field cores, and bounded candidate retries.
    The real topology callback belongs to G4-PROFILES.5.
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
  Goal: the differential-oracle campaign (§6.1) — randomized constraint sets solved by both
  `sc-constraints` and the non-shipped `csp-z3` oracle, results compared, any divergence treated as a
  bug in ours; seeds recorded so a divergence is reproducible.
  Acceptance: the campaign runs in CI behind the non-default feature; a deliberately weakened
  propagation rule makes it fail (a control seen RED); Z3 appears in no shipped artifact
  (dependency census recorded).
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.4.control`
  Status: `done`
  Goal: watch an actual propagation mutation in an isolated kernel build.
  Acceptance: the unmodified enumeration campaign passes and the weakened predicate fails by seed.
    CI runs the same control and continues to run the signed-package Z3 oracle.
  Paths: docs/tasks/artifacts/constraint_oracle/,docs/tasks/artifacts/ci_environment/producer_entries.tsv,
    .github/workflows/rust.yml,docs/book/src/spec/constraints.md.
  - [x] ROOT CAUSE (WHY + WHERE): `rg -n 'Tri::False => return Ok\(false\)' crates/sc-constraints/src/solve.rs`
    finds the unique propagation refusal at line 422, rc=0. The comparison needed a watched failing control.
  - [x] ADDRESSED: `python3 -I -B docs/tasks/artifacts/constraint_oracle/prove_propagation_control.py`
    passed the 4,000-seed unmodified campaign and caught false feasibility at seed 3, mutant rc=101, probe rc=0.
    The unchanged Z3 corpus passed at 6be42a2f in hosted run 42477163231. The current workflow adds the control.
  - [x] NO REGRESSION: both feature modes return only sc-constraints from `cargo tree -e all`, rc=0.
    The control confirms the original source bytes are unchanged. mdBook and vocabulary checks pass, rc=0.
  Commit: STITCHCAD-G1-1044.

- ID: `G4-PROFILES.4.hosted`
  Status: `pending`
  Goal: observe the current hosted differential oracle and watched mutation control together.
  Order: run after the next authorized push, following the full gate and SPINE.24 proof migrations.

- ID: `G4-PROFILES.5`
  Status: `in_progress`
  Goal: the topological verification pass (§6.1 pass 3) — curve continuity, minimum curvature radius
  for knife cuts, offset self-intersection, boundary boxes vs fabric width — with failures mapped back
  to parameter domains as structured diagnostics.
  Acceptance: each check names the parameter domain it implicates; a too-narrow cutting width produces
  a field-linked diagnostic rather than a geometric warning; the checks run in the release pipeline.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.5.width`
  Status: `done`
  Goal: share across-grain cut width with grading. D422 in PLANNING-evidence.md.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'fn across_grain' -e 'mut check: impl FnMut' 38c595be -- crates/sc-cli/src/draft/extremes.rs crates/sc-profiles/src/schema/candidates.rs`
    finds isolated measurement and caller check at lines 106 and 68, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 24 passed, rc=0. A rotated offset rejects 1000 and 1519.9999 mm,
    accepts 1520 mm and names missing grain direction. Unknown facts stay open.
  - [x] NO REGRESSION: `cargo test -p sc-cli --test extremes`, 7 passed, rc=0. Clippy and book rc=0.
  Commit: STITCHCAD-G1-1045.

- ID: `G4-PROFILES.5.boundaries`
  Status: `done`
  Goal: field-linked continuity and offset intersection diagnostics. D423 in PLANNING-evidence.md.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub fn new(curves' -e 'fn crossings_of' 43e1fb31 -- crates/sc-geometry`
    found the owned constructor and private intersection check, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 25 passed, rc=0. Joins, closure, crossings, overlaps and
    non-neighbour touches retain the supplied profile field.
  - [x] NO REGRESSION: `cargo test --offline -p sc-geometry --test offset a_curve_tighter_than_its_allowance_folds_and_the_loop_is_removed`
    passed, rc=0. Clippy and book rc=0.
  Commit: STITCHCAD-G1-1046.

- ID: `G4-PROFILES.5.radius`
  Status: `done`
  Goal: apply a selected minimum knife radius to the represented bends measured by grading.
  Acceptance: a sampled curved cut below the recorded limit rejects with the radius field;
  equality, sharp corners and an unconfigured limit have explicit tested handling.
  Paths: crates/sc-profiles,crates/sc-artifacts/src/pattern.rs,crates/sc-cli/src/draft/extremes.rs,
    docs/book/src/spec/{factory-profiles,grading}.md.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'fn tightest_bend' -e 'const CURVE_TURN' -e 'pub const PARAMETERS' 1082368c -- crates/sc-cli/src/draft/extremes.rs crates/sc-profiles/src/registry.rs`
    finds the grade-local estimate and the ten-field registry at lines 76, 77 and 61, rc=0.
    Profile candidates had no declared limit to compare with the grade measurement.
  - [x] ADDRESSED: `cargo test --offline -p sc-profiles --test schema` reports 26 passed, rc=0.
    A 5 mm sampled bend rejects a 6 mm limit and accepts a 5 mm limit. A right-angle
    boundary and an undeclared limit stay admissible to this measurement. The schema round trips.
  - [x] NO REGRESSION: `cargo test --offline -p sc-cli --test extremes` reports 7 passed, rc=0.
    The roadmap-example digest, book build and vocabulary check pass, rc=0.
  Commit: STITCHCAD-G1-1047.

- ID: `G4-PROFILES.5.radius.provenance`
  Status: `done`
  Goal: preserve circular bend radii after offsetting (D424 in PLANNING-evidence.md).
  Acceptance: an undersampled tight curve and a matching line-only outline get distinct verdicts.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'const CORNER_TURN' -e 'pub fn swallowed_edges' 90099217 -- crates/sc-artifacts/src/pattern.rs crates/sc-geometry/src/offset.rs`
    finds the angular cutoff and the offset evidence without a radius, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 27 passed, rc=0.
    Identical cut vertices reject at 5 mm for the arc and pass for the line-only source.
  - [x] NO REGRESSION: `cargo test -p sc-geometry --test offset` filtered to the circle and
    tight-scoop cases, both pass, rc=0. Clippy, book and vocabulary check pass, rc=0.
  Commit: STITCHCAD-G1-1048.

- ID: `G4-PROFILES.5.radius.cubic`
  Status: `done`
  Goal: check retained cubic bends from source derivatives. Prove a coarse cut misses a
  tight bend that the profile rejects.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'check_knife_radius(solution' -e 'minimum_circular_radius' b7ecc9f9 -- crates/sc-cli/src/draft.rs crates/sc-geometry/src/offset.rs` returns the sampled and arc paths, rc=0.
    A shallow corner and a sampled curve can share vertices (D424).
  - [x] ADDRESSED: `cargo test -p sc-profiles --test schema`, 28 passed, rc=0.
    A coarse parabola retains its 3 mm interior bend and a 2 mm allowance grows it to 5 mm.
  - [x] NO REGRESSION: `cargo test -p sc-cli --test profile_draft`, 3 passed, rc=0.
    Shallow line-only corners pass. Focused Clippy, book and vocabulary check pass, rc=0.
  Commit: STITCHCAD-G1-1050.

- ID: `G4-PROFILES.5.pipeline`
  Status: `done`
  Goal: evaluate and check the session's actual drawing for each Factory Profile candidate.
  Acceptance: a later choice can pass, and the result carries only the drawing that passed.
  Profile-driven export is owned by .7 and .13.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub fn draft' -e 'pub fn check_candidates' a79638d2 -- crates/sc-cli/src/draft.rs crates/sc-profiles/src/schema/candidates.rs`
    finds the then-separate draft and solver entry points, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test profile_draft`, 2 passed, rc=0.
    The real skirt rejects 1 mm, accepts 1520 mm, preserves the session and requires Generate.
  - [x] NO REGRESSION: `cargo test -p sc-cli --test extremes what_holds_at_the_extremes_and_what_does_not_is_what_the_book_says`, 1 passed, rc=0.
    Book, vocabulary and focused Clippy checks pass, rc=0.
  Commit: STITCHCAD-G1-1049.

- ID: `G4-PROFILES.6`
  Status: `pending`
  Goal: the per-claim evidence store (§8.1) — evidence scoped to target system + version + import
  settings + artifact hashes + procedure + observer + date + result; superseded and revoked evidence
  preserved, never overwritten; badges as derived views.
  Acceptance: one acceptance cannot make a whole profile "verified" (a test asserts the scope);
  revocation is visible in derived badges; evidence records are immutable once written, with
  supersession links.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.7`
  Status: `pending`
  Goal: the artifact policy matrix enforced (§8.2, §8.3) — states × artifact effects per requested
  artifact, with dependency closure computed per request so an irrelevant unknown cannot block an
  unrelated export, and no conservative default ever substituting for observation.
  Acceptance: the normative release §8 matrix is tested per artifact: cosmetic label → badge in
  previews/drafts, block in production; notch geometry → badge in preview, sidecar in draft, block
  in production; units → blocked everywhere. No default replaces an unknown. A blocked export names
  the unknown, its field and its resolve policy; symbolic G1 profile bindings must resolve declarations and expected field kinds before
  physical output. The closure computation is proved minimal by a case where an unrelated unknown
  does not block.
  Verification: `pending`
  Commit: `pending`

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
  Status: `pending`
  Goal: profile-driven transformations applied at their declared stage — shrinkage
  (`post_grade_pre_export`), cut/sew line swap as a named export mapping, seam-allowance
  included-in-contour vs generated-downstream, notch physical representation and encoding.
  Acceptance: each transformation is asserted at its stage by a test that would fail if it moved;
  the cut/sew swap never inverts semantic meaning (a swap changes the mapping, not the object);
  allowance policy resolution is per Factory Profile as §3.1 requires.
  Dependency: .1.resource-admission completes before profile transformation handler activation.
  Verification: `pending`
  Commit: `pending`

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
| 1 | `G4-PROFILES.6` | `pending` | persist evidence per claim |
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

This checklist verifies the dependent test contract corrected by the G1 notch leaf. All G4
implementation leaves remain pending; this is no claim that profile policy executes yet.

- [x] **REPRODUCE / ISSUE** — `.7` asked for a notch default while its Goal and normative release
  §8 forbid defaults. D58 preserves the original contradiction and its impact in defects-part4.
- [x] **ROOT CAUSE (WHY + WHERE)** — `.7` retained obsolete example wording after G0's tuned
  matrix. `bash docs/tasks/artifacts/release_contract/run_release_contract_census.sh` →
  `8 matrix rows / 0 failure(s)`, `rc=0`: notch geometry is badge/sidecar/block, with no default.
- [x] **FIX** — align `.7` Acceptance with the canonical per-artifact matrix; require symbolic G1
  bindings to resolve declarations and expected field kinds before physical output.
- [x] **ADDRESSED (verified)** — `bash docs/tasks/artifacts/release_contract/run_release_contract_census.sh`
  → `0 failure(s)`, `rc=0`; `cargo test -p sc-core --test notch_contract` → `7 passed`, `rc=0`:
  G1 retains declarations and always exposes `DeferredToG4`, without supplying physical values.
- [x] **NO REGRESSION** — `make check` → strict clippy/all Rust tests green; `make wasm` → green;
  `make book` → warning-free; release/feature censuses → `0 failure(s)`, all `rc=0`. The normative
  policy itself is unchanged and G4's actual policy enforcement stays pending.
- [x] **LOCKSTEP** — `.7` Acceptance, G1 evidence/decision, ontology implementation examples,
  closed D58 record and the live defect pointer; no G4 leaf status advances.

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
