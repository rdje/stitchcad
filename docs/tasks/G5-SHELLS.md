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
  Goal: run the hosted build matrix and junction test after SPINE.24 and an authorized push. Display the skirt on Windows when a desktop is available.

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
  Goal: pattern-scale navigation, snapping, picking, annotations and measurements in the user's units.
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
  Evidence: `git show 3fbe76a2 -- docs/tasks/G5-SHELLS.md` (macOS gestures).
- ID: `G5-SHELLS.3.nav.native.platforms`
  Status: `done`
  Evidence: STITCHCAD-G1-1165. D488: GTK restores wheel and drag under Wayland where a second WebView did not deliver gestures.

- ID: `G5-SHELLS.3.nav.native.verify`
  Status: `pending`
  Goal: X11 pointer proof and Windows pointer implementation/display when the Windows session in `.1.targets.verify.hosted` is available.

- ID: `G5-SHELLS.3.pick.range`
  Status: `done`
  Evidence: STITCHCAD-G1-1166 closes D489, which could panic or misidentify an edge or vertex at wide coordinates.
- ID: `G5-SHELLS.3.pick.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1167. Browser cut-edge selection, keyboard centre pick and both renderers verified.
- ID: `G5-SHELLS.3.snap.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1168. Both browser renderers snapped the same corner. D490 makes out-of-range screen reach return a diagnostic.
- ID: `G5-SHELLS.3.measure.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1169. Browser millimetre readout uses exact draft length. D492 fixes one-micrometre rounding errors near a half-micrometre boundary.
- ID: `G5-SHELLS.3.measure.units`
  Status: `done`
  Evidence: STITCHCAD-G1-1170. Millimetres, centimetres and inches use exact ratios and survive project changes in the same tab.
- ID: `G5-SHELLS.3.labels.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1171. Six skirt labels are separated at fit (D481), and all six stay clear of the measurement readout (D493).
- ID: `G5-SHELLS.3.pick.mac`
  Status: `done`
  Evidence: STITCHCAD-G1-1172. Metal draws the cut-edge highlight through drag, zoom and fit. Blank canvas and project open clear it.
- ID: `G5-SHELLS.3.snap.mac`
  Status: `pending`
  Goal: Shift-click snaps to a cut vertex in the macOS app and marks it through drag, zoom and fit.

- ID: `G5-SHELLS.4`
  Status: `pending`
  Goal: piece list, selection, names, multiplicity, mirrored pairs, cut-on-fold, face/wrong-side, material, layer and printed labels.
  Acceptance: every Piece field is editable or visibly read-only with a reason, and label previews match exported labels.

- ID: `G5-SHELLS.5`
  Status: `pending`
  Goal: grading panel with size sets, base size, both paths, the equivalence report and per-mode interchange options.
  Acceptance: show the sizing path, tolerance and any bounded divergence. Extreme sizes are checkable in the UI.

- ID: `G5-SHELLS.6`
  Status: `pending`
  Goal: no-code Profile Editor for parameters, constraints, evidence and artifact effects, with evidence scope visible per claim.
  Acceptance: domain experts work in plain language. Questions map to parameters and diagnostic templates. Writes use `sc-api`.

- ID: `G5-SHELLS.7`
  Status: `pending`
  Goal: uncertainty dashboard with parameter states, evidence scope, artifact effects and dependencies that block exports.
  Acceptance: trace a blocked export to its unknown, field and resolution policy. Derive badges from evidence records.

- ID: `G5-SHELLS.8`
  Status: `pending`
  Goal: export wizard with profile artifact choices, dialect, grading and cut/sew modes, policy verdicts and package preview.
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
  D491 (P3): launching the product app in Chrome requests `/favicon.ico` and returns HTTP 404. Supply the tab icon with browser polish.
  Acceptance: publish tested versions and startup and resource limits. Exercise install and update on each supported OS. Unsupported platforms produce a diagnostic.

- ID: `G5-SHELLS.12`
  Status: `pending`
  Goal: first reviewed language pack with strictest coverage for units, construction and warnings. Verify RTL layout and geometry.
  Acceptance: review the first language and safety terms, measure category coverage, use readable tokens, and prove RTL mirroring preserves grain, winding and orientation in a geometry diff.

- ID: `G5-SHELLS.13`
  Status: `pending`
  Goal: factory-quote tech pack from canonical data with piece quantities and fabrics, graded POM, stitch and SPI, allowances, notions, version, date and style ID.
  Acceptance: trace each item to its object, block on missing items with an object diagnostic, and keep size-run quantities in Order.

- ID: `G5-SHELLS.14`
  Status: `pending`
  Goal: review G5 evidence, publish parity and platform matrix, and hand the frontier to `G6-CONFORMANCE`.
  Acceptance: each clause `met` with a re-runnable check or `not met` with a named blocker.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.3.snap.mac` | `pending` | macOS cut-vertex snapping |

## Acceptance Checklist

- [x] Root cause — the native overlay previously sent only pan and zoom. `git show 4807ea1a:apps/desktop/chrome/src/viewport.ts` (`rc=0`) shows pointer-up ending capture without a pick.
- [x] Addressed — `run_desktop.py --offline --build-only` (`rc=0`). The macOS 27.2.1 window highlighted the fold at x638, y243–596. Drag moved it +80,+50 pixels. Fit restored its position, wheel kept it anchored, and blank space and undrafted open cleared it. App exit `rc=0`.
- [x] No regression — focused `sc-viewer --test shell` pick, point_selection and snap filters passed four tests (`rc=0`). `diff -rq` returned `rc=0` for the two saved projects against independent copies.

## Verification Log

2026-12-03 `.3.pick.mac`: Metal app, shared shell filters and mdBook `rc=0`.

## Commit Log

Tree seed `0e468ab0`. `.3.pick.mac` STITCHCAD-G1-1172.
