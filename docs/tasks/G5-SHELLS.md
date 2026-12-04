# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)

## Metadata

- Tree ID: `G5-SHELLS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 G5, §§2.8, 4.2, 7.3, 7.5, 7.6, 7.8 and ADR-0002.
- Created: `2026-09-29`
- Owner: repo-local workflow
## Goal

Build native and web shells over the Rust bus. Replace the `G1-SLICE.13` viewer at UI↔API↔MCP parity. Admission `G4-PROFILES.14`, conformance and pilots G6, release G7.
## Acceptance Criteria

See `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md` for the roadmap §11 clause-to-leaf table.
## Task Tree

- ID: `G5-SHELLS`
  Status: `active`
- ID: `G5-SHELLS.1`
  Status: `in_progress`
  Goal: Tauri `native-full` on Windows, macOS and Linux, shared wgpu and `sc-api` chrome (ADR-0002). Verify one CI build per OS, domain separation and §10 startup, cancellation and resources.
- ID: `G5-SHELLS.1.host`
  Status: `done` (`489f8a59`, macOS, D465–D466).
- ID: `G5-SHELLS.1.canvas`
  Status: `done`
- ID: `G5-SHELLS.1.canvas.scene`
  Status: `done` (`0e6c84cd`, geometry parity, D467–D468).
- ID: `G5-SHELLS.1.canvas.surface`
  Status: `done` (`67a512e1`, macOS, D469–D471).
- ID: `G5-SHELLS.1.targets`
  Status: `in_progress`
- ID: `G5-SHELLS.1.targets.build`
  Status: `done` (`e15383ac`, build matrix, D472).
- ID: `G5-SHELLS.1.targets.surface`
  Status: `done`
- ID: `G5-SHELLS.1.targets.surface.windows`
  Status: `done` (`779b502f`, DX12 and reparse refusal, D473–D475).
- ID: `G5-SHELLS.1.targets.surface.linux`
  Status: `done` (`1d53e7d6`, X11, D476–D477).
- ID: `G5-SHELLS.1.targets.verify`
  Status: `blocked`
- ID: `G5-SHELLS.1.targets.verify.wayland`
  Status: `done` (`692c4991`, Wayland drew five pieces at saved revision 0).
- ID: `G5-SHELLS.1.targets.verify.windows`
  Status: `done` (`dcf0e2ba`, Windows x64 check, D478).
- ID: `G5-SHELLS.1.targets.verify.hosted`
  Status: `blocked`
  Goal: G5-01 hosted builds and junction test after SPINE.24 and push. Display the skirt on Windows.
- ID: `G5-SHELLS.2`
  Status: `done`
- ID: `G5-SHELLS.2.open`
  Status: `done` (`0d6bbefb`, saved revision, diagnostic and refused-image checks).
- ID: `G5-SHELLS.2.host`
  Status: `done` (`6e17538d`, folder open, both renderers and D480).
- ID: `G5-SHELLS.2.export`
  Status: `done` (`2ec5d029`, nine browser downloads matched native CLI bytes).
- ID: `G5-SHELLS.2.persist`
  Status: `done`
- ID: `G5-SHELLS.2.persist.image`
  Status: `done` (`75d927e8`, portable images and D483).
- ID: `G5-SHELLS.2.persist.indexeddb`
  Status: `done` (`c7c16b16`, restart, D482 and D484 passed).
- ID: `G5-SHELLS.2.cancel`
  Status: `done` (`68d9b8d9`, canceled open kept the active project).
- ID: `G5-SHELLS.2.verify`
  Status: `done` (`b91325ca`, Chrome profile measured).
- ID: `G5-SHELLS.3`
  Status: `in_progress`
  Goal: Rust zoom, pan, fit, snap, pick, labels and measurements in user units. Match the book via the bus at micron precision (ADR-0002).
- ID: `G5-SHELLS.3.nav`
  Status: `in_progress`
- ID: `G5-SHELLS.3.nav.web`
  Status: `done`
  Evidence: `e16f6cca`, D485–D486.
- ID: `G5-SHELLS.3.nav.native`
  Status: `in_progress`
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
  Evidence: 1187, Xorg viewport proof.
- ID: `G5-SHELLS.3.pick.range`
  Status: `done`
  Evidence: 1166, D489, exact edge and vertex searches at wide coordinates.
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
  Status: `done` (`1dbef01b`, fold reads 660.000 mm, D494 experiment lock repair).
- ID: `G5-SHELLS.3.measure.mac.units`
  Status: `done` (`0c9e5188`, D495, Metal units and fit clearance).
- ID: `G5-SHELLS.3.labels.mac`
  Status: `done` (`ba150439`, native labels at both sizes).
- ID: `G5-SHELLS.3.pick.linux`
  Status: `done` (1179, GTK selects cut edges on Wayland).
- ID: `G5-SHELLS.3.snap.linux`
  Status: `done` (1180, GTK Shift-click snaps to the cut vertex).
- ID: `G5-SHELLS.3.measure.linux`
  Status: `done` (1181, GTK readout shares the exact formatter).
- ID: `G5-SHELLS.3.measure.linux.units`
  Status: `done` (1182, D500, inline units stay visible on Wayland).
- ID: `G5-SHELLS.3.labels.linux`
  Status: `done` (1184, Wayland draws six labels with GTK navigation and measurement).
- ID: `G5-SHELLS.4`
  Status: `done` (focused verification, live checks in `.10`).
  Goal: list and select pieces with names, multiplicity, mirroring, fold, side, material, layer and labels. Edit fields or explain read-only values. Match preview labels to exports.
- ID: `G5-SHELLS.4.list.web`
  Status: `done` (1185, Rust and worker checks, live proof in `.10`).
- ID: `G5-SHELLS.4.list.native`
  Status: `done`
  Evidence: `de50b2c7`, D503. macOS 27.2.1 displays five M × 1 rows, retains on refusal and clears undrafted. Seven hashes match.
- ID: `G5-SHELLS.4.select.web`
  Status: `done` (1189, closed browser cut outline, live proof in `.10`).
- ID: `G5-SHELLS.4.select.native`
  Status: `done` (1190, native outline and active row, D504 in `.10`).
- ID: `G5-SHELLS.4.labels.web`
  Status: `done` (1191, browser draft labels, live reload in `.10`).
- ID: `G5-SHELLS.4.labels.native`
  Status: `done` (1192, native draft labels, live proof in `.10`).
- ID: `G5-SHELLS.4.cut-plan`
  Status: `done` (1193, MCP checks the draft cut plan).
- ID: `G5-SHELLS.4.cut-plan.web`
  Status: `done` (1194, browser cut fields and fold diagnostic).
- ID: `G5-SHELLS.4.cut-plan.native`
  Status: `done` (1195, native cut fields and fold diagnostic).
- ID: `G5-SHELLS.4.materials`
  Status: `done` (1196, D506 fixed stale book claims from `8620b30b` and the G3 summary).
- ID: `G5-SHELLS.4.materials.web`
  Status: `done` (1197, browser shows checked material or open reason).
- ID: `G5-SHELLS.4.materials.native`
  Status: `done` (1198, native shows the same checked material as web).
- ID: `G5-SHELLS.4.layer-index`
  Status: `done` (1199, saved assembly layers, inheritance and refusal via MCP).
- ID: `G5-SHELLS.4.layer-index.web`
  Status: `done` (1200, browser shows the checked assembly layer).
- ID: `G5-SHELLS.4.layer-index.native`
  Status: `done` (1201, native shows the checked assembly layer).
- ID: `G5-SHELLS.4.labels.export-parity`
  Status: `done` (1202, default A0 PDF contains the six authored skirt labels once).
- ID: `G5-SHELLS.5`
  Status: `in_progress`
  Goal: show sizes, base, both paths, interchange modes, equivalence, tolerance and bounded divergence. Check extremes.
- ID: `G5-SHELLS.5.size-set`
  Status: `done` (1203, MCP size set matches release preview).
- ID: `G5-SHELLS.5.size-set.web`
  Status: `done` (1204, browser base, order and diagnostic).
- ID: `G5-SHELLS.5.size-set.native`
  Status: `done` (1205, native base, size order and diagnostic).
- ID: `G5-SHELLS.5.regenerate.web`
  Status: `done` (1206, browser regeneration and per-size seam findings).
- ID: `G5-SHELLS.5.regenerate.native`
  Status: `done` (1207, native recipe report from the current drawing's session).
- ID: `G5-SHELLS.5.rule-intake`
  Status: `done` (1208, D507). With skirt hip at 1000 mm, `draft` then `grade` now measures XS intake at 40 mm and M at 45 mm. Previously XS carried M's declaration and refused.
- ID: `G5-SHELLS.5.rule-evidence`
  Status: `done` (1209, D508). Authored skirt `grade` finds 16 waist differences of up to 780 µm. Scoped the old outline-only claim in both chapters.
- ID: `G5-SHELLS.5.grade.web`
  Status: `done` (1210, browser rule run and equivalence findings).
- ID: `G5-SHELLS.5.grade.native`
  Status: `done` (1211, native rule grading uses the active drafting session).
- ID: `G5-SHELLS.5.extremes.web`
  Status: `done` (1212, browser end-size verdicts and reader evidence).
- ID: `G5-SHELLS.6`
  Status: `pending`
  Goal: plain-language Profile Editor for parameters, constraints, scoped evidence and artifact effects. Map questions to parameter and diagnostic templates via `sc-api`.
- ID: `G5-SHELLS.7`
  Status: `pending`
  Goal: uncertainty dashboard with evidence scope and export dependencies. Trace blocks to unknowns, fields and policy. Derive badges from evidence.
- ID: `G5-SHELLS.8`
  Status: `pending`
  Goal: wizard for profile artifacts, dialect, grading, cut/sew and policy. Honor blocks, record manifest options, preview files, report progress and cancel.
- ID: `G5-SHELLS.9`
  Status: `pending`
  Goal: prove UI↔API↔MCP parity per command and through agent workflows on every native and web target. Own gaps.
- ID: `G5-SHELLS.10`
  Status: `pending`
  Goal: shipped-app pointer, key, focus and screen-reader CI. D496 (P2): two initial fold clicks after undrafted→drafted gave the macOS WebView focus. Retry worked. Fix delivery. D499 (P3): QEMU can reorder drag events. Xorg Shift-click kept the edge highlight. Verify native input.
  D501 (P2): Chrome lookup returned the regular profile in 3,889 s. D504 (P2): isolated macOS app lookup timed out in 631 s despite 15 s. Verify bounded targeting and selection. D505 (P3): cached and rebuilt labels differed. Pin Wasm and image digests on live reload.
- ID: `G5-SHELLS.11`
  Status: `pending`
  Goal: platform matrix, installation, upgrades, rollback and first run. Acceptance: record versions and limits, exercise installs and updates, diagnose unsupported targets.
  D491 (P3): supply the tab icon after Chrome's `/favicon.ico` 404. D502 (P2): managed Chrome woke its shared updater off-checkout. Verify the local launch without that side effect.
- ID: `G5-SHELLS.12`
  Status: `pending`
  Goal: reviewed language pack for units, construction and warnings. Acceptance: review safety terms and coverage, use readable tokens and verify RTL preserves grain, winding and orientation.
- ID: `G5-SHELLS.13`
  Status: `pending`
  Goal: quote pack with quantities, fabrics, graded POM, stitch, SPI, allowances, notions, version, date and style ID. Trace items to objects, block missing items and keep size-run quantities in Order.
- ID: `G5-SHELLS.14`
  Status: `pending`
  Goal: publish parity and platform evidence, then hand off to `G6-CONFORMANCE`. Give met clauses runnable checks and open clauses named blockers.
## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.5` | `in_progress` | Native extreme-size checks. |

## Acceptance Checklist

- [x] Root cause — old Wasm lacks the extreme-size export (Node rc=1).
- [x] Addressed — worker matches CLI reader, 18 verdicts and findings (rc=0).
- [x] No regression — open bounds, refusal, grading and eight hashes pass (rc=0).
## Verification Log

2026-12-04 UTC: exact Rust, release Wasm, worker/page and book pass. Live proof `.10`.
## Commit Log

Seed `0e468ab0`. STITCHCAD-G1-1212.
