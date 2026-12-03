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
  Result: typed profiles and versioned round-trip. `git show 1a14d78b -- docs/tasks/G4-PROFILES.md`.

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
  Result: the typed AST round-trips and explains each rule with factory-visible field names. Evidence in .2.syntax and .2.explanations.

- ID: `G4-PROFILES.2.syntax`
  Status: `done`
  Result: AST admission (D421). `git show 4e3992e6 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.2.explanations`
  Status: `done`
  Result: labelled rule explanations. `git show 810aa940 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.3`
  Status: `done`
  Goal: deterministic §6.1 solving, field-linked conflicts and bounded geometry retries.
  Verification: .3.solve and .3.candidates. Geometry belongs to .5.
  Commit: STITCHCAD-G1-1042, STITCHCAD-G1-1043.

- ID: `G4-PROFILES.3.solve`
  Status: `done`
  Result: scoped solving and field explanations. `git show f1816523 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.3.candidates`
  Status: `done`
  Result: bounded retries and open facts. `git show 3a90eed7 -- docs/tasks/G4-PROFILES.md`.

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
  Result: rotated width limits (D422). `git show 43e1fb31 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.boundaries`
  Status: `done`
  Result: boundary failures (D423). `git show 1082368c -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.radius`
  Status: `done`
  Result: bend limit and sharp corners. `git show 90099217 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.radius.provenance`
  Status: `done`
  Result: retained bend provenance (D424). `git show a79638d2 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.radius.cubic`
  Status: `done`
  Result: cubic radius before and after offset. `git show 8cf028b6 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.5.pipeline`
  Status: `done`
  Result: checked session redraw and width. `git show b7ecc9f9 -- docs/tasks/G4-PROFILES.md`.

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
  Result: durable evidence and scoped badges. `git show b9fed5c5 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.6.links`
  Status: `done`
  Result: exact versioned citations. `git show 26a160fa -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7`
  Status: `in_progress`
  Goal: enforce release §8 per requested artifact without substituting defaults.
  Acceptance: exercise all matrix cells, prove an unrelated unknown does not block, report
  the blocked field and resolution path, and validate symbolic field kinds before physical export.

- ID: `G4-PROFILES.7.effects`
  Status: `done`
  Result: 24 policy cells. `git show 6ad4ec99 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.closure`
  Status: `done`
  Result: closure scope and cycles. `git show 3547d55e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.bindings`
  Status: `done`
  Result: scoped pin and type checks. `git show 03448552 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.dxf-policy`
  Status: `done`
  Result: format refusals and provenance. `git show d0ed38c8 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.dxf-writer`
  Status: `done`
  Result: R12 format and six named layers (D426). `git show d90af9aa -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.constraint-scope`
  Status: `done`
  Result: scoped retries and rule inputs. `git show 95cf266f -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.dxf-session`
  Status: `done`
  Result: pinned retries and save protection (D427). `git show 7cf06236 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.notch-policy`
  Status: `done`
  Result: omission counts, drills and blocking. `git show c924ded6 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.allowance-policy`
  Status: `done`
  Result: open allowance and layer mappings. `git show 799d33bc -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.cut-scope`
  Status: `done`
  Result: D438 scoped cutting checks. `git show 489b4d2f -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.pdf`
  Status: `done`
  Result: scoped full-scale PDF review through `.7.pdf.*` and `.7.symbols.pdf`.

- ID: `G4-PROFILES.7.pdf.units`
  Status: `done`
  Result: fixed-scale units and notices. `git show 37e4c48a -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.pdf.allowance`
  Status: `done`
  Result: rendered allowance cases. `git show ad5261f3 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.pdf.notches`
  Status: `done`
  Result: PDF strokes, omissions and refusals. `git show 3062affe -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.pdf.material`
  Status: `done`
  Result: compensation and fixed-scale square. `git show 53619132 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.verify`
  Status: `pending`
  Goal: cross-target policy and release checks after implementing the agreed artifact policy.

- ID: `G4-PROFILES.7.pdf.labels`
  Status: `done`
  Result: D442 caption clearance. `git show a875314a -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols`
  Status: `in_progress`
  Goal: resolve each physical role against the selected Factory Profile.

- ID: `G4-PROFILES.7.symbols.registry`
  Status: `done`
  Result: private versioned bindings. `git show fc720158 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.roles`
  Status: `done`
  Result: exact role and provenance by context. `git show a041dc27 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.policy`
  Status: `done`
  Result: field policy by context, stage and style. `git show 7bb7030e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.geometry`
  Status: `done`
  Result: exact physical settings and refusal by role. `git show 8d2adad3 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.source`
  Status: `done`
  Result: logical drawings round-trip and physical writers require preparation. `git show 8b458257 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.author`
  Status: `done`
  Result: named, saved and mirrored bound marks. `git show b4eaa6e0 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.pdf`
  Status: `done`
  Result: PDF dimension contexts, omissions and D443 fixed. `git show f4365c93 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.dxf`
  Status: `done`
  Result: named DXF dimensions and selective omission. `git show da31da24 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.dxf.layers`
  Status: `done`
  Result: scoped DXF layers and source. `git show fbe5e78a -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.hpgl`
  Status: `done`
  Result: prepared strokes and native role scope through `.paths` and `.session`.

- ID: `G4-PROFILES.7.symbols.hpgl.paths`
  Status: `done`
  Result: per-mark plotter strokes and V quantization. `git show a0dea532 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.symbols.hpgl.session`
  Status: `done`
  Result: pinned HPGL role scope, strokes and used pens. `git show a3b1dbf4 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release`
  Status: `in_progress`
  Goal: complete production policy and packages.

- ID: `G4-PROFILES.7.release.dxf.policy`
  Status: `done`
  Result: scoped DXF production inputs and D444 corrected. `git show df20a27f -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.dxf.session`
  Status: `done`
  Result: saved DXF pin, scoped geometry and unapproved preflight. `git show 00181ead -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.hpgl`
  Status: `done`
  Result: scoped plotter checks and D445 reference guard. `git show cce3bf4b -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.pdf`
  Status: `done`
  Result: scoped PDF inputs and true-scale layout. `git show 82714c84 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package`
  Status: `in_progress`
  Goal: prepare an immutable, complete, unapproved candidate under roadmap §9.
  Children: `.files`, `.manifest`, `.scope`, `.prepare`; cross-target verification is `.7.verify`.

- ID: `G4-PROFILES.7.release.package.files`
  Status: `done`
  Result: exact in-memory file inventories. `git show 81a99e11 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.manifest`
  Status: `done`
  Result: nine fields, pending scope and D446–D448 fixed. `git show cbbadcba -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.scope`
  Status: `done`
  Result: declared construction carries revision-bound scope in previews.

- ID: `G4-PROFILES.7.release.package.sizes`
  Status: `done`
  Result: declared sizes, carried sample and D449 fixed. `git show a66e41fe -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.materials`
  Status: `done`
  Result: revisioned material references and explicit gaps. `git show ac228092 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.cut`
  Status: `done`
  Result: scoped cut plan and live fold check. `git show f0feb1d6 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.accounts`
  Status: `done`
  Result: walked accounts, declared fusing and D450 fixed. `git show 70f918bb -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.notions`
  Status: `done`
  Result: placed-button count and unresolved copies. `git show bef6f6ba -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.fasteners`
  Status: `done`
  Result: paired CB zipper openings and count. `git show 9df37523 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.hook-bar`
  Status: `done`
  Result: waistband anchors, pair count and D451 fixed. `git show 09abd238 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.ease`
  Status: `done`
  Result: revisioned ease scopes and D452 fixed. `git show 3451596b -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.owners`
  Status: `done`
  Result: explicit source owners and D453 fixed. `git show 042de873 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.prepare`
  Status: `done`
  Result: first sealed PDF candidate and two-tile visual check. `git show 4c01b3ce -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.symbols`
  Status: `done`
  Result: D454 fixed across four DXF writers. `git show ba0ec461 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.targets`
  Status: `done`
  Result: named R12 package sealing. `git show 57ff2010 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.plot`
  Status: `done`
  Result: HPGL package sealing and D455 fixed. `git show 1673c956 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.7.release.package.multiple`
  Status: `done`
  - [x] ROOT CAUSE (WHY + WHERE): `git grep -n -F 'stage_candidate(&mut self.base, checked, &replayed, manifest)' 1673c956 -- crates/sc-cli/src/session.rs`, 1 match, rc=0. Only one render pair could seal.
  - [x] ADDRESSED: `cargo test -p sc-mcp --test admission -- prepare_release`, 4 passed, rc=0. Six exact members and ordered sources, with duplicate and late failure refusals.
  - [x] NO REGRESSION: `bash scripts/run_make.sh book && bash scripts/check_book_censuses.sh`, rendered list example and passed censuses, rc=0. Native run: 19 passed.
  Commit: STITCHCAD-G1-1137.

- ID: `G4-PROFILES.7.release.package.construction`
  Status: `pending`
  Goal: seal reference folds and hardware marks. HPGL uses closed cuts; zipper placement leaves notches separate.

- ID: `G4-PROFILES.8`
  Status: `done`
  Result: four-layer precedence and 16 subsets. `git show bdee2097 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.layers`
  Status: `done`
  Result: all 16 layer subsets and conflicts (D431). `git show 17337647 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.session`
  Status: `done`
  Result: exact pinned native composition. `git show 27045491 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.scope`
  Status: `done`
  Result: scoped geometry and target rules.

- ID: `G4-PROFILES.8.scope.scalars`
  Status: `done`
  Result: scoped scalar fields and limits. `git show 4c8d7ec4 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.scope.geometry`
  Status: `done`
  Result: used shrinkage and notches.

- ID: `G4-PROFILES.8.scope.material`
  Status: `done`
  Result: sourced scaling and open pairs. `git show db9003f1 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.scope.notches`
  Status: `done`
  Result: notch layer scope (D434). `git show bdee2097 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.boolean-domain`
  Status: `done`
  Result: Boolean restrictions and retries (D432). `git show 16dd97fd -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.8.rule-vocabulary`
  Status: `done`
  Result: validated enum symbols (D433). `git show 89d8759e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.9`
  Status: `done`
  Result: native typed interview. `git show 31273cc4 -- docs/tasks/G4-PROFILES.md`. Human observation in .12.

- ID: `G4-PROFILES.9.command`
  Status: `done`
  Result: shared versioned staging. `git show 6ee539e1 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.9.stale-save`
  Status: `done`
  Result: stale saves refuse (D435). `git show 21265fa5 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.9.open-project`
  Status: `done`
  Result: saved identity retained (D436). `git show 7294e0ca -- docs/tasks/G4-PROFILES.md`.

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
  Result: fixed scale and rings. `git show e2847438 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.drawing`
  Status: `done`
  Result: placed outlines, marks and labels.

- ID: `G4-PROFILES.10.drawing.boundaries`
  Status: `done`
  Result: row layout and width. `git show ec05d63a -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.drawing.marks`
  Status: `done`
  Goal: plot piece marks and labels.

- ID: `G4-PROFILES.10.drawing.paths`
  Status: `done`
  Result: path order and used pens. `git show ee49d163 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.drawing.labels`
  Status: `done`
  Result: plot labels and refusals. `git show 3002766e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile`
  Status: `done`
  Result: native plots use the pinned profile and its uncertainty.

- ID: `G4-PROFILES.10.profile.pens`
  Status: `done`
  Result: pinned pens and D437 fixed. `git show 36ddd3d3 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile.geometry`
  Status: `done`
  Goal: apply linked geometry and material fields, and show any pen preference.

- ID: `G4-PROFILES.10.profile.geometry.cutting`
  Status: `done`
  Result: width retry and knife limits. `git show c6215eb8 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile.geometry.material`
  Status: `done`
  Result: compensated plot geometry and open material. `git show d518ff2d -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile.geometry.allowance`
  Status: `done`
  Goal: plot the contour selected by allowance policy.

- ID: `G4-PROFILES.10.profile.geometry.allowance-open`
  Status: `done`
  Result: open cut retains draw and drills. `git show 57f18f00 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile.geometry.allowance-downstream`
  Status: `done`
  Result: full/net limits and omissions. `git show 316339cb -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile.geometry.notch-open`
  Status: `done`
  Result: open notch omission and refusal. `git show f50a1e3e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile.geometry.notch-shapes`
  Status: `done`
  Result: notch dimensions and V collapse. `git show 0a7538b0 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.profile.geometry.qualifications`
  Status: `done`
  Result: pen, radius and width qualifications. `git show 8b1af7e8 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.10.receiver`
  Status: `blocked`
  Needs a known-good plot, device model, mode, tool assignments, settings and operator observations.
  `git ls-files -- '*.plt' '*.hpgl' '*.hpg'` returned no paths. The conformance and decision records contain no documented sample.
  Compare geometry, scale, pen roles, marks and labels. Keep supplied generated plots ignored and retain provenance and the repeatable recipe.

- ID: `G4-PROFILES.11`
  Status: `done`
  Result: private profile sharing gates and redaction. Appointments remain external. `git show 51cfb536 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.preview`
  Status: `done`
  Result: allowlisted preview and digest. `git show 8436c187 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.packet`
  Status: `done`
  Result: canonical packet, exact digest and retries. `git show 62535a3e -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.review`
  Status: `done`
  Result: trusted contributor consent gates handoff. Two distinct reviewers additionally gate publication.

- ID: `G4-PROFILES.11.review.packet`
  Status: `done`
  Result: isolated canonical verifier. `git show 59428973 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.review.authorization`
  Status: `done`
  Result: digest-bound distinct human roles. `git show d738d31c -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.review.signatures`
  Status: `done`
  Result: three OpenSSH signatures against trusted roles yield the approved packet.

- ID: `G4-PROFILES.11.review.signatures.statement`
  Status: `done`
  Result: native signable role bytes. `git show 796f1222 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.review.signatures.verify`
  Status: `done`
  Result: OpenSSH verifies exact bytes and roles. `git show 6697b63c -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.review.handoff`
  Status: `done`
  Result: consent and publication gates, D440 fixed. `git show 51cfb536 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.11.redaction`
  Status: `done`
  Result: redacted admission diagnostics (D439). `git show c71653fd -- docs/tasks/G4-PROFILES.md`.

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
  Result: downstream contour and invalid mapping (D428). `git show 90b8fbf4 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.13.notch`
  Status: `done`
  Result: slit geometry (D429). `git show 25b8ce1f -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.13.notch-width`
  Status: `done`
  Result: 4 mm V mouths and 6.25 mm tips. `git show 3dcbe63d -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.13.shrinkage-policy`
  Status: `done`
  Result: material qualifiers and refusals (D430). `git show d9d97998 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.13.shrinkage`
  Status: `done`
  Result: signed material compensation. `git show 8f1a34b9 -- docs/tasks/G4-PROFILES.md`.

- ID: `G4-PROFILES.13.shrinkage-radius`
  Status: `done`
  Result: compensated bend limits. `git show 7e339fdb -- docs/tasks/G4-PROFILES.md`.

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
| 1 | `G4-PROFILES.7.release.package.construction` | `pending` | preserve fold edges and hardware marks |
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
