# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)

## Metadata

- Tree ID: `G5-SHELLS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 gate **G5 — Application shells & validated 2D UX** (sources: §7.3
  runtime profiles, §7.5 tech pack, §7.6 i18n shipping, §7.7 viewport, §7.8 parity, §2.8 no-code,
  ADR-0002)
- Created: `2026-09-29`
- Owner: repo-local workflow

## Goal

Implement the native and web UX over the shared Rust bus and prove UI↔API↔MCP parity.

## Entry criteria

- `G4-PROFILES.14` records verified contracts, remaining evidence and the ruling allowing G5 to start.
- Reuse the canvas topology measured in `G1-SLICE.13` and replace the dev viewer at workflow parity.

## Non-Goals

Conformance and factory pilots belong to G6. Production and release policy belong to G7.
The TypeScript shell delegates domain logic to `sc-api` (ADR-0002).

## Acceptance Criteria (gate G5 exit, clause by clause)

| Roadmap G5 exit clause | Leaf |
| --- | --- |
| Tauri native (Win/macOS/Linux) per runtime profiles | `.1` |
| WASM web per runtime profiles | `.2` |
| full UX spec: 2D drafting canvas | `.3` |
| full UX spec: piece manager | `.4` |
| full UX spec: grading panel | `.5` |
| full UX spec: full Profile Editor | `.6` |
| full UX spec: uncertainty dashboard | `.7` |
| full UX spec: export wizard | `.8` |
| UI↔API↔MCP parity table proven by agent E2E on all targets | `.9` |
| real native UI test suite (pointer/keyboard/focus/screen-reader) | `.10` |
| supported OS/browser matrix + installer/update behavior | `.11` |
| i18n first complete language pack (reviewed, thresholded) + RTL verified | `.12` |
| minimum tech pack contents complete enough for a factory quote | `.13` |

## Task Tree

- ID: `G5-SHELLS`
  Status: `active`
  Goal: shipped shells with a validated 2D UX and proven front-end parity.
  Children: `.1` … `.14`

- ID: `G5-SHELLS.1`
  Status: `in_progress`
  Goal: Tauri `native-full` on Windows, macOS and Linux, with the ADR-0002 canvas and domain logic behind `sc-api`.
  Acceptance: one CI build per OS, mechanically enforced separation of domain logic, and startup, cancellation and resource behavior per roadmap §10.

- ID: `G5-SHELLS.1.host`
  Status: `done`
  Evidence: `git show 489f8a59 -- docs/tasks/G5-SHELLS.md`. macOS opened revision 0 and refused invalid paths. D465 corrected the runtime license graph. D466 proved rejection of forced schema entries.

- ID: `G5-SHELLS.1.canvas`
  Status: `done`
  Goal: compose native wgpu with Tauri chrome and display a saved draft using the shared Rust geometry and viewport.

- ID: `G5-SHELLS.1.canvas.scene`
  Status: `done`
  Evidence: `git show 0e6c84cd -- docs/tasks/G5-SHELLS.md`. Rust geometry matched the CLI. D467 rejects overflow. D468 restores all 29 viewer coverage entries.

- ID: `G5-SHELLS.1.canvas.surface`
  Status: `done`
  Evidence: `git show 67a512e1 -- docs/tasks/G5-SHELLS.md`. macOS drew and refit the skirt. D469 removed the unreviewed parser, D470 corrected profile coverage, and D471 isolated test app discovery.

- ID: `G5-SHELLS.1.targets`
  Status: `in_progress`
  Goal: extend the native surface to Windows and Linux and wire platform build checks.

- ID: `G5-SHELLS.1.targets.build`
  Status: `done`
  Evidence: `git show e15383ac -- docs/tasks/G5-SHELLS.md`. Three runner jobs configured. Local launcher and D472 build store controls passed.

- ID: `G5-SHELLS.1.targets.surface`
  Status: `done`
  Goal: integrate the native drawing surface on Windows and Linux.

- ID: `G5-SHELLS.1.targets.surface.windows`
  Status: `done`
  Evidence: `git show 779b502f -- docs/tasks/G5-SHELLS.md`. DX12 and reparse refusal landed, with D473–D475 evidence.

- ID: `G5-SHELLS.1.targets.surface.linux`
  Status: `done`
  Goal: compose Vulkan drawing and controls through GTK. Ubuntu ARM64 used local QEMU disks and installed read-only firmware.

- ID: `G5-SHELLS.1.targets.verify`
  Status: `pending`
  Goal: verify hosted builds, native Windows execution and Wayland. Record scopes separately from the macOS and Linux X11 results.

- ID: `G5-SHELLS.2`
  Status: `pending`
  Goal: the WASM web app under the `wasm-viewer` profile — real browser execution, files + IndexedDB
  persistence, the published capability matrix honoured rather than assumed.
  Acceptance: the browser matrix (WebGPU baseline, fallback strategy, COOP/COEP, startup size,
  cancellation) is measured and published; a project loads, evaluates, renders and exports in the
  browser; anything the profile excludes is visibly excluded, not silently degraded.

- ID: `G5-SHELLS.3`
  Status: `pending`
  Goal: the 2D drafting canvas as product UX — zoom/pan at pattern scale, snapping, picking,
  annotations, measurement feedback in the user's units, over the dev shell's command coverage.
  Acceptance: the UX spec chapter in the book is implemented feature-for-feature; every interaction is
  a bus command; precision at micron scale is demonstrated, not asserted (ADR-0002's coordinate concern).

- ID: `G5-SHELLS.4`
  Status: `pending`
  Goal: the piece manager — list, select, rename, multiplicity, mirrored pairs, cut-on-fold,
  face/wrong-side, material assignment, layer index, printed label data.
  Acceptance: every field the ontology declares for a Piece is editable or visibly read-only with a
  reason; label data preview matches what export writes.

- ID: `G5-SHELLS.5`
  Status: `pending`
  Goal: the grading panel — size sets, base size, both instantiation paths, the equivalence report and
  the per-mode grading interchange options.
  Acceptance: a user can see which path produced a size and what the declared tolerance was; extreme
  sizes are checkable from the UI; a divergence is presented as a bounded equivalence, not hidden.

- ID: `G5-SHELLS.6`
  Status: `pending`
  Goal: the full Profile Editor (beyond G4's minimal guided editor) — no-code authoring of parameters,
  constraints, evidence and artifact effects, in plain language, with per-claim evidence scope visible.
  Acceptance: a domain expert never writes JSON or a constraint expression; every question maps to a
  parameter and a diagnostic template; the editor writes through `sc-api` commands only.

- ID: `G5-SHELLS.7`
  Status: `pending`
  Goal: the uncertainty dashboard — known / assumed / unknown states per parameter, evidence and its
  scope, artifact effects, and the dependency closure that explains why an export is blocked.
  Acceptance: a blocked export can be traced from the message to the unknown, its field and its resolve
  policy; badges are derived views of evidence records, never independent claims.

- ID: `G5-SHELLS.8`
  Status: `pending`
  Goal: the export wizard — artifact selection per profile `accepts`, mode selection (dialect, grading
  mode, cut/sew mapping), the policy-matrix verdict per artifact, and the release package preview.
  Acceptance: the wizard cannot produce an artifact the policy matrix blocks; every choice it makes is
  recorded in the manifest; a preview shows exactly what will be written.

- ID: `G5-SHELLS.9`
  Status: `pending`
  Goal: prove the UI↔API↔MCP **workflow parity** invariant — the coverage table generated from the
  command list, plus agent end-to-end runs on every target.
  Acceptance: the table is generated, not hand-written triplication; each workflow row names its UI
  path, API command and MCP tool; an agent completes each workflow on native and web; a gap is a defect
  with an owner, not a note.

- ID: `G5-SHELLS.10`
  Status: `pending`
  Goal: a real native UI test suite — pointer, keyboard, focus and screen-reader behaviour — because
  MCP tests are not UI tests.
  Acceptance: the suite runs in CI on at least one native target; accessibility failures are defects
  with owners; the suite drives the shipped shell, not a mock of it.

- ID: `G5-SHELLS.11`
  Status: `pending`
  Goal: the supported OS/browser matrix plus installer and update behaviour (install, upgrade,
  rollback, first-run).
  Acceptance: the matrix is published with tested versions; installer and update paths are exercised on
  each supported OS; an unsupported platform fails with a diagnostic, not a crash.

- ID: `G5-SHELLS.12`
  Status: `pending`
  Goal: the first complete language pack — reviewed, with review-coverage thresholds by importance
  (units, construction and approval warnings strictest) — and RTL verified: layout mirrored, geometry
  untouched.
  Acceptance: coverage thresholds are measured per category; a RTL locale mirrors layout while grain,
  winding and orientation are provably unchanged (a geometry-diff test, not a screenshot); machine
  tokens never render raw.

- ID: `G5-SHELLS.13`
  Status: `pending`
  Goal: minimum tech-pack contents complete enough for a factory quote — piece list with cut quantity
  and fabric, POM with grade, stitch type and SPI per seam, seam allowance per edge, notions,
  version/date/style id — generated from canonical structured content, never hand-edited.
  Acceptance: each content item traces to a domain object; a missing item blocks the tech pack with a
  diagnostic naming the object; size-run quantities stay in the Order object, not the design.

- ID: `G5-SHELLS.14`
  Status: `pending`
  Goal: G5 exit review — every clause cited against evidence, the parity table and OS/browser matrix
  published, the frontier handed to `G6-CONFORMANCE`.
  Acceptance: each clause `met` with a re-runnable check or `not met` with a named blocker.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.1.targets.verify` | `pending` | exercise the integrated platforms |

## Decisions

- `.9` proves agent parity and `.10` exercises the native keyboard, pointer and accessibility paths.
- `.3`–`.8` track the UX panels separately for book review and parity checks.

## Open Questions

- Web editing scope follows the measured `.2` matrix. The first language needs a reviewer and safety-term coverage (`.12`).

## Blockers

- `.1.targets.verify` owns Windows and Wayland display runs and hosted builds.

## Acceptance Checklist

### G5-SHELLS.1.targets.surface.linux

- [x] Root cause — X11 capture `rc=0` showed zero pattern pixels after GTK resize (D477). Late direct presentation erased the controls. Mesa and XDG needed guarded destinations (D476).
- [x] Addressed — Ubuntu 24.04.5 ARM64 X11 with Mesa software Vulkan, launcher `rc=0`. Five pieces at revision 0. At 840×620 after resize, 10657 cut pixels and 54 notch pixels alongside the controls. Absent adapter kept opening and displayed a diagnostic.
- [x] No regression — 13 project checksums `rc=0`, five ambient cache candidates absent. Linux runtime graph 213 declarations, no Z3. Mac launcher and book `rc=0`. Wayland and hardware proof stay pending.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-03` | `.1.targets.surface.windows` | Windows store target, macOS build and focused tests, book | `rc=0` |
| `2026-12-03` | `.1.targets.surface.linux` | Linux build and resize, missing Vulkan, macOS build, book | `rc=0` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| tree seed | `0e468ab0` | Original task tree and doctrine checks |
| `.1.targets.surface.windows` | `779b502f` | DX12 and reparse refusal |
| `.1.targets.surface.linux` | `STITCHCAD-G1-1152` | GTK composition and local caches |

## Changelog

- `2026-09-29`: Tree created by `PLANNING.3` with 14 leaves mapped to the G5 exit clauses.
