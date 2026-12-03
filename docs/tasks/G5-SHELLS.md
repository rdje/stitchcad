# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)

## Metadata

- Tree ID: `G5-SHELLS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 gate **G5 — Application shells & validated 2D UX**
  Sources: §7.3 profiles, §7.5 tech pack, §7.6 i18n, §4.2 viewport precision, §7.8 parity, §2.8 no-code, ADR-0002.
- Created: `2026-09-29`
- Owner: repo-local workflow

## Goal

Implement the native and web UX over the Rust bus and prove UI↔API↔MCP parity. G6 owns conformance and pilots. G7 owns release.

`G4-PROFILES.14` admits G5. Reuse the `G1-SLICE.13` canvas topology and replace the dev viewer at workflow parity.

## Acceptance Criteria

See `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md` for the roadmap §11 clause-to-leaf table.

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
  Evidence: `git show 489f8a59 -- docs/tasks/G5-SHELLS.md` (macOS, D465–D466).

- ID: `G5-SHELLS.1.canvas`
  Status: `done`
  Goal: compose native wgpu with Tauri chrome and display a saved draft using the shared Rust geometry and viewport.

- ID: `G5-SHELLS.1.canvas.scene`
  Status: `done`
  Evidence: `git show 0e6c84cd -- docs/tasks/G5-SHELLS.md` (geometry parity, D467–D468).

- ID: `G5-SHELLS.1.canvas.surface`
  Status: `done`
  Evidence: `git show 67a512e1 -- docs/tasks/G5-SHELLS.md` (macOS, D469–D471).

- ID: `G5-SHELLS.1.targets`
  Status: `in_progress`
  Goal: extend the native surface to Windows and Linux and wire platform build checks.

- ID: `G5-SHELLS.1.targets.build`
  Status: `done`
  Evidence: `git show e15383ac -- docs/tasks/G5-SHELLS.md` (build matrix, D472).

- ID: `G5-SHELLS.1.targets.surface`
  Status: `done`
  Goal: integrate the native drawing surface on Windows and Linux.

- ID: `G5-SHELLS.1.targets.surface.windows`
  Status: `done`
  Evidence: `git show 779b502f -- docs/tasks/G5-SHELLS.md`. DX12 and reparse refusal landed, with D473–D475 evidence.

- ID: `G5-SHELLS.1.targets.surface.linux`
  Status: `done`
  Evidence: `git show 1d53e7d6 -- docs/tasks/G5-SHELLS.md` (X11, D476–D477).

- ID: `G5-SHELLS.1.targets.verify`
  Status: `blocked`
  Goal: close G5-01 after hosted builds and a Windows display run.

- ID: `G5-SHELLS.1.targets.verify.wayland`
  Status: `done`
  Evidence: `git show 692c4991 -- docs/tasks/G5-SHELLS.md`. Native Wayland opened revision 0 and drew five pieces.

- ID: `G5-SHELLS.1.targets.verify.windows`
  Status: `done`
  Evidence: `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md` (Windows x64 check, D478).

- ID: `G5-SHELLS.1.targets.verify.hosted`
  Status: `blocked`
  Goal: run the build matrix and junction test after the authorized push (`SPINE.24` first). Execute the skirt on a Windows desktop when a display session is available.

- ID: `G5-SHELLS.2`
  Status: `done`
  Result: the browser opens, draws, exports, saves and reopens projects. Chrome profile evidence is in `.2.verify`.

- ID: `G5-SHELLS.2.open`
  Status: `done`
  Evidence: `git show 0d6bbefb -- docs/tasks/G5-SHELLS.md`. Saved revision, diagnostic and refused-image controls passed.

- ID: `G5-SHELLS.2.host`
  Status: `done`
  Evidence: `git show 6e17538d -- docs/tasks/G5-SHELLS.md`. Folder opening, both renderers and D480 passed.

- ID: `G5-SHELLS.2.export`
  Status: `done`
  Evidence: `git show 2ec5d029 -- docs/tasks/G5-SHELLS.md`. Nine browser downloads matched the native CLI bytes.

- ID: `G5-SHELLS.2.persist`
  Status: `done`
  Result: the same project image can reopen from a file or from IndexedDB.

- ID: `G5-SHELLS.2.persist.image`
  Status: `done`
  Evidence: `git show 75d927e8 -- docs/tasks/G5-SHELLS.md`. Portable images and D483.

- ID: `G5-SHELLS.2.persist.indexeddb`
  Status: `done`
  Evidence: `git show c7c16b16 -- docs/tasks/G5-SHELLS.md`. Restart, D482 and D484 passed.

- ID: `G5-SHELLS.2.cancel`
  Status: `done`
  Evidence: `git show 68d9b8d9 -- docs/tasks/G5-SHELLS.md`. Pending open canceled and active project retained.

- ID: `G5-SHELLS.2.verify`
  Status: `done`
  Evidence: `git show b91325ca -- docs/tasks/G5-SHELLS.md`. Chrome profile measured.

- ID: `G5-SHELLS.3`
  Status: `in_progress`
  Goal: product canvas with pattern-scale navigation, snapping, picking, annotations and measurements in the user's units.
  D481: the skirt's printed labels overlap at the default browser fit. Place annotations legibly across zoom levels.
  Acceptance: implement the book's UX, route each interaction through the bus, and demonstrate micron-scale precision (ADR-0002).

- ID: `G5-SHELLS.3.nav`
  Status: `in_progress`
  Goal: zoom, pan and fit through the shared Rust viewport contract.

- ID: `G5-SHELLS.3.nav.web`
  Status: `done`
  Evidence: `git show e16f6cca -- docs/tasks/G5-SHELLS.md`. Navigation and D485–D486.

- ID: `G5-SHELLS.3.nav.native`
  Status: `in_progress`
  Goal: native viewport navigation across the control surface and canvas.

- ID: `G5-SHELLS.3.nav.native.controls`
  Status: `done`
  Evidence: `git show 83157996 -- docs/tasks/G5-SHELLS.md` (macOS toolbar, D487).

- ID: `G5-SHELLS.3.nav.native.pointer`
  Status: `done`
  Evidence: STITCHCAD-G1-1164. macOS wheel anchor, reverse wheel, captured drag and fit.

- ID: `G5-SHELLS.3.nav.native.platforms`
  Status: `done`
  Evidence: STITCHCAD-G1-1165. D488: GTK restores wheel and drag under Wayland where a second WebView did not deliver gestures.

- ID: `G5-SHELLS.3.nav.native.verify`
  Status: `pending`
  Goal: X11 pointer proof and Windows pointer implementation/display when the Windows session in `.1.targets.verify.hosted` is available.

- ID: `G5-SHELLS.3.pick.web`
  Status: `pending`
  Goal: identify edges and vertices under the browser pointer through the existing Rust picking and snapping contract.

- ID: `G5-SHELLS.4`
  Status: `pending`
  Goal: the piece manager — list, select, rename, multiplicity, mirrored pairs, cut-on-fold,
  face/wrong-side, material assignment, layer index, printed label data.
  Acceptance: every Piece field is editable or visibly read-only with a reason, and label previews match exported labels.

- ID: `G5-SHELLS.5`
  Status: `pending`
  Goal: grading panel with size sets, base size, both paths, the equivalence report and per-mode interchange options.
  Acceptance: show the sizing path, tolerance and any bounded divergence. Extreme sizes are checkable in the UI.

- ID: `G5-SHELLS.6`
  Status: `pending`
  Goal: the full Profile Editor (beyond G4's minimal guided editor) — no-code authoring of parameters,
  constraints, evidence and artifact effects, in plain language, with per-claim evidence scope visible.
  Acceptance: domain experts work in plain language. Questions map to parameters and diagnostic templates. Writes use `sc-api`.

- ID: `G5-SHELLS.7`
  Status: `pending`
  Goal: the uncertainty dashboard — known / assumed / unknown states per parameter, evidence and its
  scope, artifact effects, and the dependency closure that explains why an export is blocked.
  Acceptance: trace a blocked export to its unknown, field and resolution policy. Derive badges from evidence records.

- ID: `G5-SHELLS.8`
  Status: `pending`
  Goal: the export wizard — artifact selection per profile `accepts`, mode selection (dialect, grading
  mode, cut/sew mapping), the policy-matrix verdict per artifact, and the release package preview.
  Acceptance: blocked artifacts stay blocked. Record every choice in the manifest, preview every file, and make long exports report progress and support cancellation.

- ID: `G5-SHELLS.9`
  Status: `pending`
  Goal: prove UI↔API↔MCP workflow parity with generated command coverage and agent runs on every target.
  Acceptance: each generated row names its UI path, API command and MCP tool. Agents complete each workflow on native and web. Assign owners to gaps.

- ID: `G5-SHELLS.10`
  Status: `pending`
  Goal: native UI tests for pointer, keyboard, focus and screen readers.
  Acceptance: drive the shipped app in CI on at least one native target and assign owners to accessibility failures.

- ID: `G5-SHELLS.11`
  Status: `pending`
  Goal: supported OS/browser matrix, installation, upgrades, rollback and first run.
  Acceptance: publish tested versions and startup and resource limits. Exercise install and update on each supported OS. Unsupported platforms produce a diagnostic.

- ID: `G5-SHELLS.12`
  Status: `pending`
  Goal: the first complete language pack — reviewed, with review-coverage thresholds by importance
  (units, construction and approval warnings strictest) — and RTL verified: layout mirrored, geometry
  untouched.
  Acceptance: review the first language and safety terms, measure category coverage, use readable tokens, and prove RTL mirroring preserves grain, winding and orientation in a geometry diff.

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
| 1 | `G5-SHELLS.3.pick.web` | `pending` | browser edge and vertex inspection |

## Acceptance Checklist

- [x] Root cause — `git show 3fbe76a2:apps/desktop/src/canvas/gtk_viewport.rs` (`rc=0`) showed draw-only GTK composition. In Weston the tested second WebView left the five-piece drawing stationary on wheel and drag (D488).
- [x] Addressed — Linux `scripts/run_desktop.py --offline --build-only` `rc=0`. Weston 13 displayed wheel zoom anchored at the seam, reverse zoom and a 41 px right, 240 px up drag crossing into the controls. Fit restored all five pieces.
- [x] No regression — toolbar input worked and `sha256sum -c target/desktop/project-before.sha256` checked all 13 files (`rc=0`). The macOS launcher built and the guest shut down cleanly.

## Verification Log

2026-12-03 `.3.nav.native.platforms`: `python3 -I -B scripts/run_desktop.py --offline --build-only` on Linux and macOS, live Weston UI, saved-file comparison and book `rc=0`.

## Commit Log

Tree seed `0e468ab0`. `.3.nav.native.platforms` STITCHCAD-G1-1165.
