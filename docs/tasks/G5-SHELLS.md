# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)

## Metadata

- Tree ID: `G5-SHELLS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 gate **G5 — Application shells & validated 2D UX**
  Sources: §7.3 profiles, §7.5 tech pack, §7.6 i18n, §4.2 viewport precision, §7.8 parity, §2.8 no-code, ADR-0002.
- Created: `2026-09-29`
- Owner: repo-local workflow

## Goal

Build native and web UX over the Rust bus with UI↔API↔MCP parity. Reuse `G1-SLICE.13` and replace the dev viewer at parity. `G4-PROFILES.14` admits G5. G6 owns conformance and pilots, G7 release.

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
  Goal: hosted builds and junction test after SPINE.24 and push. Display the skirt on Windows.
- ID: `G5-SHELLS.2`
  Status: `done`
  Result: browser opens, draws, exports, saves and reopens. Chrome evidence in `.2.verify`.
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
  Evidence: `b91325ca`. Chrome profile measured.
- ID: `G5-SHELLS.3`
  Status: `in_progress`
  Goal: pattern-scale navigation, snapping, picking, annotations and measurements in the user's units.
  Acceptance: implement the book's UX, route each interaction through the bus, and demonstrate micron-scale precision (ADR-0002).
- ID: `G5-SHELLS.3.nav`
  Status: `in_progress`
  Goal: zoom, pan and fit through the shared Rust viewport contract.
- ID: `G5-SHELLS.3.nav.web`
  Status: `done`
  Evidence: `e16f6cca`, D485–D486.
- ID: `G5-SHELLS.3.nav.native`
  Status: `in_progress`
  Goal: native viewport navigation across the control surface and canvas.
- ID: `G5-SHELLS.3.nav.native.controls`
  Status: `done`
  Evidence: `83157996` (macOS toolbar, D487).
- ID: `G5-SHELLS.3.nav.native.pointer`
  Status: `done`
  Evidence: `3fbe76a2` (macOS gestures).
- ID: `G5-SHELLS.3.nav.native.platforms`
  Status: `done`
  Evidence: `2526d85b`, D488. GTK restores Wayland input.
- ID: `G5-SHELLS.3.nav.native.verify`
  Status: `blocked`
  Goal: Windows pointer implementation needs `.1.targets.verify.hosted`.
- ID: `G5-SHELLS.3.nav.x11`
  Status: `done`
  Evidence: STITCHCAD-G1-1187. Xorg viewport proof.
- ID: `G5-SHELLS.3.pick.range`
  Status: `done`
  Evidence: STITCHCAD-G1-1166, D489. Exact edge and vertex searches at wide coordinates.
- ID: `G5-SHELLS.3.pick.web`
  Status: `done`
  Evidence: `2373c618`. Both browser renderers and keyboard pick.
- ID: `G5-SHELLS.3.snap.web`
  Status: `done`
  Evidence: `33fab3a3`, D490. Both renderers snap the same corner.
- ID: `G5-SHELLS.3.measure.web`
  Status: `done`
  Evidence: `0d03d92c`, D492. Exact draft length rounding.
- ID: `G5-SHELLS.3.measure.units`
  Status: `done`
  Evidence: `1e166c91`. Units persist on open.
- ID: `G5-SHELLS.3.labels.web`
  Status: `done`
  Evidence: `4807ea1a`, D481, D493. Labels clear the readout.
- ID: `G5-SHELLS.3.pick.mac`
  Status: `done`
  Evidence: `0d460d43`. Metal cut-edge pick.
- ID: `G5-SHELLS.3.snap.mac`
  Status: `done`
  Evidence: `64dce41a`. Metal vertex snap.
- ID: `G5-SHELLS.3.measure.mac`
  Status: `done`
  Evidence: `1dbef01b`. Fold reads 660.000 mm. D494 repairs the experiment lock.
- ID: `G5-SHELLS.3.measure.mac.units`
  Status: `done`
  Evidence: `0c9e5188`, D495. Metal units and fit clearance.
- ID: `G5-SHELLS.3.labels.mac`
  Status: `done`
  Evidence: `ba150439`. Native labels at both sizes.
- ID: `G5-SHELLS.3.pick.linux`
  Status: `done`
  Evidence: STITCHCAD-G1-1179. GTK selects cut edges on Wayland.
- ID: `G5-SHELLS.3.snap.linux`
  Status: `done`
  Evidence: STITCHCAD-G1-1180. GTK Shift-click snaps to the cut vertex.
- ID: `G5-SHELLS.3.measure.linux`
  Status: `done`
  Evidence: STITCHCAD-G1-1181. GTK readout shares the exact formatter.
- ID: `G5-SHELLS.3.measure.linux.units`
  Status: `done`
  Evidence: STITCHCAD-G1-1182, D500. Inline units stay visible on Wayland.
- ID: `G5-SHELLS.3.labels.linux`
  Status: `done`
  Evidence: STITCHCAD-G1-1184. Wayland draws six labels with GTK navigation and measurement.
- ID: `G5-SHELLS.4`
  Status: `in_progress`
  Goal: piece list, selection, names, multiplicity, mirrored pairs, cut-on-fold, face/wrong-side, material, layer and printed labels.
  Acceptance: editable Piece fields or reasons for read-only values. Preview labels match exports.
- ID: `G5-SHELLS.4.list.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1185. Rust, WebAssembly worker and DOM checks passed. Live browser proof belongs to `.10`.
- ID: `G5-SHELLS.4.list.native`
  Status: `done`
  Evidence: `de50b2c7`. On macOS 27.2.1 all five M × 1 rows are reachable after D503. Refusal retained them and undrafted cleared them. Seven saved hashes matched.
- ID: `G5-SHELLS.4.select.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1189. Browser piece choices highlight closed cut outlines. Live browser checks stay in `.10`.
- ID: `G5-SHELLS.5`
  Status: `pending`
  Goal: grading panel with size sets, base size, both paths, equivalence report and per-mode interchange options.
  Acceptance: show path, tolerance and bounded divergence. Check extreme sizes.
- ID: `G5-SHELLS.6`
  Status: `pending`
  Goal: plain-language Profile Editor for parameters, constraints, scoped evidence and artifact effects.
  Acceptance: questions map to parameters and diagnostic templates. Writes use `sc-api`.
- ID: `G5-SHELLS.7`
  Status: `pending`
  Goal: dashboard for uncertainty states, evidence scope and export dependencies.
  Acceptance: trace blocks to unknowns, fields and policy. Derive badges from evidence.
- ID: `G5-SHELLS.8`
  Status: `pending`
  Goal: export wizard for profile artifacts, dialect, grading, cut/sew modes, policy and package preview.
  Acceptance: honor artifact blocks, record options in the manifest, preview files, report progress and cancel long exports.
- ID: `G5-SHELLS.9`
  Status: `pending`
  Goal: prove UI↔API↔MCP parity by command coverage and agent runs on each target.
  Acceptance: every coverage row names UI, API and MCP paths. Agents complete native and web workflows. Own gaps.
- ID: `G5-SHELLS.10`
  Status: `pending`
  Goal: native pointer, key, focus and screen-reader tests. Run the shipped app in CI on a native target.
  D496 (P2): two first fold clicks after undrafted→drafted open focused the macOS WebView. Retry worked. Trace and fix first-click delivery.
  D499 (P3): QEMU can reorder drag events. Automated Shift-click kept the edge highlight on Xorg. Verify native input delivery.
  D501 (P2): Chrome lookup took 3,889 s and returned the regular profile. Verify selection in a targeted tab with bounded waits.
- ID: `G5-SHELLS.11`
  Status: `pending`
  Goal: platform matrix, installation, upgrades, rollback and first run.
  D491 (P3): Chrome gets 404 for `/favicon.ico`. Supply the tab icon.
  D502 (P2): managed Chrome woke its shared updater outside the checkout. Verify a local test browser launch with no updater side effect.
  Acceptance: record versions and limits, exercise installs and updates, and diagnose unsupported targets.
- ID: `G5-SHELLS.12`
  Status: `pending`
  Goal: review a language pack, especially units, construction and warnings. Verify RTL layout and geometry.
  Acceptance: review safety terms and coverage, use readable tokens and show RTL preserves grain, winding and orientation.
- ID: `G5-SHELLS.13`
  Status: `pending`
  Goal: factory-quote tech pack from canonical data with piece quantities and fabrics, graded POM, stitch and SPI, allowances, notions, version, date and style ID.
  Acceptance: trace each item to its object, block on missing items with an object diagnostic, and keep size-run quantities in Order.
- ID: `G5-SHELLS.14`
  Status: `pending`
  Goal: publish G5 parity and platform evidence. Hand off to `G6-CONFORMANCE`.
  Acceptance: each clause `met` with a runnable check or `not met` with a named blocker.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.4` | `in_progress` | Native piece selection. |

## Acceptance Checklist

- [x] Root cause — prior Wasm refused the piece-selection action (`rc=1`).
- [x] Addressed — Rust and worker checks `rc=0`. Two closed outlines track pan, zoom and fit.
- [x] No regression — edge readout, refusal, blank and undrafted states, three hashes, and byte-identical save (`rc=0`).

## Verification Log

2026-12-03 UTC: Rust, Wasm, DOM/Canvas 2D harness and book censuses pass.

## Commit Log

Seed `0e468ab0`. STITCHCAD-G1-1189.
