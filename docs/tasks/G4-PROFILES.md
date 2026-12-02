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
| HPGL writer and known-good real-plotter comparison | `.10` |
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
  Result: 15 schema tests cover eight AST kinds, eight refusals, depth 28/29 and the example digest.
  Evidence: `git show 4e3992e6 -- docs/tasks/G4-PROFILES.md` (D421).

- ID: `G4-PROFILES.2.explanations`
  Status: `done`
  Result: 16 schema tests cover labelled rules, open units and missing fields.
  Evidence: `git show 810aa940 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.3`
  Status: `done`
  Goal: deterministic §6.1 solving, field-linked conflicts and bounded geometry retries.
  Verification: .3.solve and .3.candidates. Geometry belongs to .5.
  Commit: STITCHCAD-G1-1042, STITCHCAD-G1-1043.

- ID: `G4-PROFILES.3.solve`
  Status: `done`
  Result: 20 schema tests cover four outcomes, DXF and PDF scopes, field explanations and exact overflow.
  Evidence: `git show f1816523 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.3.candidates`
  Status: `done`
  Result: 23 schema tests cover deterministic retries, solver and attempt limits, and open facts.
  Evidence: `git show 3a90eed7 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.4`
  Status: `in_progress`
  Goal: seeded §6.1 comparison with dev-only Z3 and a watched failing propagation control.
  Acceptance: current hosted verdict and no Z3 dependency in shipped builds.

- ID: `G4-PROFILES.4.control`
  Status: `done`
  Result: 4,000 baseline seeds pass; the mutation falsely accepts seed 3 and fails as intended.
  Evidence: `git show 38c595be -- docs/tasks/G4-PROFILES.md`. Hosted Z3 run 42477163231 covers 6be42a2f.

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
  Result: 24 tests cover a 1520 mm rotated width, tighter limits and missing grain (D422).
  Evidence: `git show 43e1fb31 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.boundaries`
  Status: `done`
  Result: 25 tests cover field-linked gaps, crossings, overlaps and non-neighbour touches (D423).
  Evidence: `git show 1082368c -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.radius`
  Status: `done`
  Result: 26 tests cover the 5 mm bend limit, sharp corners, absence and schema round trip.
  Evidence: `git show 90099217 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.radius.provenance`
  Status: `done`
  Result: 27 tests cover retained circular bends, including an arc and lines with equal cut vertices.
  Evidence: `git show a79638d2 -- docs/tasks/G4-PROFILES.md` (D424).

- ID: `G4-PROFILES.5.radius.cubic`
  Status: `done`
  Result: 28 tests cover a 3 mm source cubic interior radius and 5 mm after offset (D424).
  Evidence: `git show 8cf028b6 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.pipeline`
  Status: `done`
  Result: session preparation reruns the reference skirt, rejects 1 mm and accepts 1520 mm.
  Evidence: `git show b7ecc9f9 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.6`
  Status: `done`
  Goal: §8.1 immutable evidence history and exact claim badges.

- ID: `G4-PROFILES.6.records`
  Status: `done`
  Result: 31 tests cover exact observation scope, immutability and predecessor links.
  Evidence: `git show 7b627ba6 -- docs/tasks/G4-PROFILES.md`.
  ROUTING EVIDENCE: M7 rejected the rendered anchor as a file, D425 under G0-CONTRACT.4.link-fragments.

- ID: `G4-PROFILES.6.ledger`
  Status: `done`
  Result: 34 tests cover append-only evidence, save/reopen, withdrawal and scoped badges.
  Evidence: `git show b9fed5c5 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.6.links`
  Status: `done`
  Result: 36 tests cover exact citations and historical version scope.
  Evidence: `git show 26a160fa -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7`
  Status: `in_progress`
  Goal: enforce release §8 per requested artifact without substituting defaults.
  Acceptance: exercise all matrix cells, prove an unrelated unknown does not block, report
  the blocked field and resolution path, and validate symbolic field kinds before physical export.

- ID: `G4-PROFILES.7.effects`
  Status: `done`
  Result: 2 artifact-policy tests cover all 24 cells and state-derived provenance.
  Evidence: `git show 6ad4ec99 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.closure`
  Status: `done`
  Result: 4 artifact-policy tests cover closure scope, unrelated fields and reached cycles.
  Evidence: `git show 3547d55e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.bindings`
  Status: `done`
  Result: 3 tests cover exact pin, target, type refusals, open units and scoped pens.
  Evidence: `git show 03448552 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.dxf-policy`
  Status: `done`
  Result: 5 tests cover open format refusals, resolution paths and provenance.
  Evidence: `git show d0ed38c8 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.dxf-writer`
  Status: `done`
  Result: 7 profile tests and 8 legacy tests cover R12 format settings, notices and refusals.
  D426 resolved in the DXF chapter. The single-size writer declares all six layers.
  Evidence: `git show d90af9aa -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.constraint-scope`
  Status: `done`
  Result: 30 schema tests cover scoped retries, active rule inputs and unrelated observations.
  Evidence: `git show 95cf266f -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.dxf-session`
  Status: `done`
  Result: 10 tests cover pinned retries, save/reopen, open units and atomic path refusal (D427).
  Evidence: `git show 7cf06236 -- docs/tasks/G4-PROFILES.md`.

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
  Result: 14 tests cover both layer mappings with open allowance, omission and explicit blocking.
  Evidence: `git show 799d33bc -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8`
  Status: `done`
  Goal: profile composition and precedence (§8.1) — hard restrictions > factory overrides >
  preferences > defaults, with conflicts visible rather than silently resolved.
  Acceptance: a conflict between two layers is reported with both sources; precedence is a tested
  property over generated layer combinations; the resolved value carries its provenance layer.
  Verification: 8 composition tests and 38 named export tests, including all 16 layer subsets and
  conflicts with both sources. Evidence in .8.layers through .8.scope.notches.
  Commit: STITCHCAD-G1-1075.

- ID: `G4-PROFILES.8.layers`
  Status: `done`
  Result: 7 tests cover all 16 subsets, source conflicts and factory-capability fallback (D431).
  Evidence: `git show 17337647 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.session`
  Status: `done`
  Result: 30 export tests cover the pinned format selections, decisions and exact stored profile bytes.
  Evidence: `git show 27045491 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.scope`
  Status: `done`
  Goal: compose used geometry and target-rule fields without resolving unused dependencies.

- ID: `G4-PROFILES.8.scope.scalars`
  Status: `done`
  Result: 34 export tests cover targeted field layers, cutting limits and source conflicts.
  Evidence: `git show 4c8d7ec4 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.scope.geometry`
  Status: `done`
  Goal: compose shrinkage and notch declarations only when the drawing and candidate use them.

- ID: `G4-PROFILES.8.scope.material`
  Status: `done`
  Result: 36 export tests cover sourced X/Y scaling, the original profile bytes and open pairs.
  Evidence: `git show db9003f1 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.scope.notches`
  Status: `done`
  Result: 38 export tests cover sourced V width, conflicts and downstream retries (D434).
  Evidence: `git show bdee2097 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.boolean-domain`
  Status: `done`
  Result: 31 export and 32 schema checks cover restricted boolean retries and authored order (D432).
  Evidence: `git show 16dd97fd -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.rule-vocabulary`
  Status: `done`
  Result: 32 export and 15 kernel tests cover valid excluded symbols and invalid unknown symbols (D433).
  Evidence: `git show 89d8759e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.9`
  Status: `done`
  Goal: the minimal guided Profile Editor (§2.8, G4 exit) — a CLI interview or a single-page form over
  `sc-api` that produces the typed AST; plain-language questions; machine tokens never rendered raw;
  strings externalised per the i18n architecture chosen at G0.
  Acceptance: a user never types JSON or a constraint expression; every question maps to a parameter
  and its diagnostic template; the editor writes through the same commands the API exposes (no private
  mutation path).
  Verification: the native CLI saves and uses a typed profile. API parity in .9.command. Human observation remains .12.
  Commit: STITCHCAD-G1-1079.

- ID: `G4-PROFILES.9.command`
  Status: `done`
  Result: replay and API share versioned staging, with evidence, retry and authority checks.
  Evidence: `git show 6ee539e1 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.9.stale-save`
  Status: `done`
  Result: D435 refuses stale saves. Reopen and restage preserve newer measurements. Single-writer store.
  Evidence: `git show 21265fa5 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.9.open-project`
  Status: `done`
  Result: D436 fixed. API open, save and replay keep the saved identity. Wrong identity refuses reopen.
  Evidence: `git show 7294e0ca -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.9.interview`
  Status: `done`
  Result: Fluent interview, typed rules, unknowns, cancellation and a saved R12 export.
  Evidence: `git show 31273cc4 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10`
  Status: `in_progress`
  Goal: the HPGL/PLT writer (§7.5) — plotter-unit scale (1016 units/inch), `IP`/`SC` calibration,
  pen-per-function mapping, `LB` labels with size/qty, path optimization, notch-as-geometry vs tool
  commands — plus real-plotter reference evidence. Keep generated plot files in ignored storage.
  Acceptance: the fixture's provenance (plotter model, settings, who produced it) is recorded; our
  output is compared against it semantically and byte-wise where the format allows; pen mapping comes
  from the profile, and an `assumed` pen map is badged as such.
  Verification: `pending`
  Commit: `pending`

- ID: `G4-PROFILES.10.outline`
  Status: `done`
  Result: 3 tests cover exact one-inch scale, 102 connected points and bad rings.
  Evidence: `git show e2847438 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.drawing`
  Status: `done`
  Goal: lay out pieces and add per-function paths, labels, marks and travel reduction.

- ID: `G4-PROFILES.10.drawing.boundaries`
  Status: `done`
  Result: 5 tests cover fixed-scale row layout, both pens, overwidth and bad sew rings.
  Evidence: `git show ec05d63a -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.drawing.marks`
  Status: `done`
  Goal: add semantic paths, marks and labels to the placed pieces.

- ID: `G4-PROFILES.10.drawing.paths`
  Status: `done`
  Result: 7 tests cover paths before cuts, scoped pen use and refusal of missing pens.
  Evidence: `git show ee49d163 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.drawing.labels`
  Status: `done`
  Result: 9 tests cover size, quantity, draft and assumption labels, width and control-byte refusal.
  Evidence: `git show 3002766e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile`
  Status: `in_progress`
  Goal: bind actual use to the pinned profile, emit a draft through session/API and preserve uncertainty.

- ID: `G4-PROFILES.10.profile.pens`
  Status: `done`
  Goal: wire saved plotter profiles to replay and API export, applying their used pen roles.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n profile_hpgl_draft 3002766e -- crates/sc-cli/src/session.rs`, rc=1. D437 native probe staged only the DXF companion, then exported without replacement. The API checked only the main path, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-mcp --test admission profile_hpgl_export_`, 2 passed, rc=0. Saved pens, badges, open refusal and companion overwrite protection.
  - [x] NO REGRESSION: named DXF session candidate test, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1084.

- ID: `G4-PROFILES.10.profile.geometry`
  Status: `in_progress`
  Goal: apply linked geometry and material fields, and show any pen preference.

- ID: `G4-PROFILES.10.profile.geometry.cutting`
  Status: `done`
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n max_cutting_width_mm 36ddd3d3 -- crates/sc-cli/src/artifact_profile/hpgl.rs`, rc=0. The draft refused these fields.
  - [x] ADDRESSED: `cargo test -p sc-mcp --test admission profile_hpgl_export_`, 3 passed, rc=0. Width retries from 1 to 20 mm. A 5 mm bend meets 5 mm and refuses 6 mm.
  - [x] NO REGRESSION: named DXF candidate test, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1085.

- ID: `G4-PROFILES.10.profile.geometry.material`
  Status: `done`
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n shrinkage_xy_pct c6215eb8 -- crates/sc-cli/src/artifact_profile/hpgl.rs`, rc=0. The draft refused the material field.
  - [x] ADDRESSED: `cargo test -p sc-mcp --test admission profile_hpgl_export_`, 4 passed, rc=0. 20% changes 400 to 500 units, with exported width and bend checks. Open material badges or blocks.
  - [x] NO REGRESSION: five DXF shrinkage checks, nine HPGL tests, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1086.

- ID: `G4-PROFILES.10.profile.geometry.allowance`
  Status: `in_progress`
  Goal: select the plotted contour from the seam-allowance policy and qualify any omission.

- ID: `G4-PROFILES.10.profile.geometry.allowance-open`
  Status: `done`
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n seam_allowance_policy d518ff2d -- crates/sc-cli/src/artifact_profile/hpgl.rs`, rc=0. Open allowance refused.
  - [x] ADDRESSED: `cargo test -p sc-mcp --test admission profile_hpgl_export_`, 5 passed, rc=0. Draw and drill preserved; cut and notches omitted; hard block still refuses.
  - [x] NO REGRESSION: 9 HPGL writer tests, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1087.

- ID: `G4-PROFILES.10.profile.geometry.allowance-downstream`
  Status: `pending`
  Goal: select the allowance-bearing or net contour, check the selected geometry and retain the mode.

- ID: `G4-PROFILES.10.receiver`
  Status: `pending`
  Goal: compare a known-good physical receiver sample, retaining its provenance and reproducible recipe.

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
  Result: 17 named DXF tests cover selecting the downstream contour and detecting an invalid mapping (D428).
  Evidence: `git show 90b8fbf4 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.13.notch`
  Status: `done`
  Goal: apply the resolved slit depth at export and refuse shapes lacking a physical representation.
  - [x] ROOT CAUSE (WHY + WHERE): D429, `cargo test -p sc-cli --test artifact_profile a_profile_replaces_authored_slit_depth_at_export` measured ten 5 mm strokes against the profile's 6.25 mm, rc=101 before the fix. The writer received only the authored stroke.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 20 passed, rc=0. Applied depth,
    retained profile value and refused missing directions, unsupported shapes and zero depth.
  - [x] NO REGRESSION: 8 legacy DXF tests, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1064.

- ID: `G4-PROFILES.13.notch-width`
  Status: `done`
  Goal: add explicit notch width and render a named V draft without inferring width from sample data.
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -e 'pub struct NotchSpec' -e 'notch.code !=' 25b8ce1f -- crates/sc-profiles/src/schema.rs crates/sc-cli/src/artifact_profile.rs` finds a widthless declaration and slit-only writer binding, rc=0.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 22 passed, rc=0. Measured 4 mm
    mouths and 6.25 mm tips. Legacy sample data alone refuses with the width field.
  - [x] NO REGRESSION: schema and evidence 39 passed, legacy writer 8 passed, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1065.

- ID: `G4-PROFILES.13.shrinkage-policy`
  Status: `done`
  Goal: make unavailable shrinkage visible or refuse the draft according to its declared effect.
  - [x] ROOT CAUSE (WHY + WHERE): D430, `cargo test -p sc-cli --test artifact_profile shrinkage`
    before the writer binding, rc=101. The draft ignored an open observation and a mandatory block.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 24 passed, rc=0. Open drawings
    retain the original coordinates and gain a badge and record. A mandatory block stages nothing.
  - [x] NO REGRESSION: legacy DXF tests, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1066.

- ID: `G4-PROFILES.13.shrinkage`
  Status: `done`
  Result: 27 named DXF tests cover signed exported coordinates, width and tessellation.
  Evidence: `git show 8f1a34b9 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.13.shrinkage-radius`
  Status: `done`
  Goal: check retained cut bends under material compensation.
  - [x] ROOT CAUSE (WHY + WHERE): `cargo test -p sc-cli --test artifact_profile shrinkage_checks_retained_bends_at_the_exported_scale`, baseline rc=101. The draft rejected the original 5 mm radius before scaling.
  - [x] ADDRESSED: `cargo test -p sc-cli --test artifact_profile`, 28 passed, rc=0. Equal factors grow
    or contract a retained bend. Unequal factors pass above the limit or refuse with both bounds.
  - [x] NO REGRESSION: preparation 3 and schema 31 passed, Clippy and book rc=0.
  Commit: STITCHCAD-G1-1068.

- ID: `G4-PROFILES.13.target-geometry`
  Status: `pending`
  Goal: complete the remaining notch dimensions and target encodings when their physical contracts are available.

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
| 1 | `G4-PROFILES.10.profile.geometry.allowance-downstream` | `pending` | apply resolved allowance to HPGL |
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
