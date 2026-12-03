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

## Acceptance Criteria

Roadmap §11 G5 maps to native and web (`.1`–`.2`), product panels (`.3`–`.8`), parity and native UI tests (`.9`–`.10`), distribution (`.11`), localization (`.12`), and the tech pack (`.13`). The prior clause table is in `dcf0e2ba`.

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
  Evidence: `git show 1d53e7d6 -- docs/tasks/G5-SHELLS.md`. X11 GTK resize and missing Vulkan passed. D476 localized caches and D477 fixed overlapping painters.

- ID: `G5-SHELLS.1.targets.verify`
  Status: `blocked`
  Goal: close G5-01 after hosted builds and a Windows display run.

- ID: `G5-SHELLS.1.targets.verify.wayland`
  Status: `done`
  Evidence: `git show 692c4991 -- docs/tasks/G5-SHELLS.md`. Native Wayland opened revision 0 and drew five pieces.

- ID: `G5-SHELLS.1.targets.verify.windows`
  Status: `done`
  Evidence: Windows x64 desktop and store test `cargo check` `rc=0` on Ubuntu ARM64 with Rust 1.100.1 and LLVM 18. DX12 graph excludes Z3. D478 updates the native profile synopsis. STITCHCAD-G1-1154.

- ID: `G5-SHELLS.1.targets.verify.hosted`
  Status: `blocked`
  Goal: run the build matrix and junction test after the authorized push (`SPINE.24` first). Execute the skirt on a Windows desktop when a display session is available.

- ID: `G5-SHELLS.2`
  Status: `in_progress`
  Goal: the `wasm-viewer` app loads, evaluates, draws and exports with file and IndexedDB persistence.
  Acceptance: measure WebGPU, fallback, COOP/COEP, startup and cancellation. Display unavailable capabilities.

- ID: `G5-SHELLS.2.open`
  Status: `done`
  Evidence: `git show 0d6bbefb -- docs/tasks/G5-SHELLS.md`. Saved revision, diagnostic and refused-image controls passed.

- ID: `G5-SHELLS.2.host`
  Status: `done`
  Goal: serve saved folders through a guarded launcher (D480) and reuse the development renderer.

- ID: `G5-SHELLS.2.export`
  Status: `pending`
  Goal: download artifacts from an open project through the shared Rust export commands.

- ID: `G5-SHELLS.3`
  Status: `pending`
  Goal: the 2D drafting canvas as product UX — zoom/pan at pattern scale, snapping, picking,
  annotations, measurement feedback in the user's units, over the dev shell's command coverage.
  D481: the skirt's printed labels overlap at the default browser fit. Place annotations legibly across zoom levels.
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
| 1 | `G5-SHELLS.2.export` | `pending` | expose browser export |

## Open Questions

- Web editing scope follows the measured `.2` matrix. The first language needs a reviewer and safety-term coverage (`.12`).

## Acceptance Checklist

For completed desktop build and surface lanes, follow their immutable commit receipts above.

### G5-SHELLS.2.host

- [x] Root cause — `git show 0d6bbefb:scripts/dev_shell.sh` `rc=0` showed only the session launcher and a fixed site deletion before output-path checks (D480).
- [x] Addressed — Chrome 158 selected a real folder through the new launcher. WebGPU and Canvas 2D each drew five pieces, refit on resize, preserved the previous project on refusal and cleared for an undrafted project (`rc=0`).
- [x] No regression — 27 development viewer checks and five byte-matched exports, book `rc=0`. Both linked-parent fixtures refused with `rc=2` and preserved the control files.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-03` | `.2.host` | Chrome, dev viewer, path controls and book | `rc=0` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| tree seed | `0e468ab0` | Original task tree and doctrine checks |
| `.1.targets.surface.windows` | `779b502f` | DX12 and reparse refusal |
| `.1.targets.surface.linux` | `STITCHCAD-G1-1152` | GTK composition and local caches |
| `.2.host` | `STITCHCAD-G1-1156` | Browser launch and folder selection |

## Changelog

- `2026-09-29`: Tree created by `PLANNING.3` with 14 leaves mapped to the G5 exit clauses.
