# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)

## Metadata

- Tree ID: `G5-SHELLS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 G5, §§2.8, 4.2, 7.3, 7.5, 7.6, 7.8 and ADR-0002.
- Created: `2026-09-29`
- Owner: repo-local workflow
## Goal

Build native and web shells over the Rust bus. Replace `G1-SLICE.13` at UI↔API↔MCP parity. `G4-PROFILES.14` admits G5, G6 owns lab and pilots, G7 release.
## Acceptance Criteria

See `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md` for the roadmap §11 clause-to-leaf table.
## Task Tree

- ID: `G5-SHELLS`
  Status: `active`
- ID: `G5-SHELLS.1`
  Status: `in_progress`
  Goal: native Tauri, wgpu and `sc-api` (ADR-0002). Verify CI per OS, domain boundaries and §10 budgets.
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
  Status: `done` (`692c4991`, Wayland, five pieces at revision 0).
- ID: `G5-SHELLS.1.targets.verify.windows`
  Status: `done` (`dcf0e2ba`, Windows x64 check, D478).
- ID: `G5-SHELLS.1.targets.verify.hosted`
  Status: `blocked`
  Goal: Windows display, hosted builds and junction check after SPINE.24 and push.
- ID: `G5-SHELLS.2`
  Status: `done`
- ID: `G5-SHELLS.2.open`
  Status: `done` (`0d6bbefb`, revision and refused-image checks).
- ID: `G5-SHELLS.2.host`
  Status: `done` (`6e17538d`, folder open, both renderers and D480).
- ID: `G5-SHELLS.2.export`
  Status: `done` (`2ec5d029`, nine downloads matched CLI bytes).
- ID: `G5-SHELLS.2.persist`
  Status: `done`
- ID: `G5-SHELLS.2.persist.image`
  Status: `done` (`75d927e8`, portable images and D483).
- ID: `G5-SHELLS.2.persist.indexeddb`
  Status: `done` (`c7c16b16`, restart, D482 and D484 passed).
- ID: `G5-SHELLS.2.cancel`
  Status: `done` (`68d9b8d9`, cancel kept the project).
- ID: `G5-SHELLS.2.verify`
  Status: `done` (`b91325ca`, Chrome profile measured).
- ID: `G5-SHELLS.3`
  Status: `in_progress`
  Goal: Rust zoom, pan, fit, snap, pick, labels and user-unit measurements via the bus at micron precision (ADR-0002).
- ID: `G5-SHELLS.3.nav`
  Status: `in_progress`
- ID: `G5-SHELLS.3.nav.web`
  Status: `done` (`e16f6cca`, D485–D486).
- ID: `G5-SHELLS.3.nav.native`
  Status: `in_progress`
- ID: `G5-SHELLS.3.nav.native.controls`
  Status: `done` (`83157996`, macOS toolbar, D487).
- ID: `G5-SHELLS.3.nav.native.pointer`
  Status: `done` (`3fbe76a2`, macOS gestures).
- ID: `G5-SHELLS.3.nav.native.platforms`
  Status: `done` (`2526d85b`, D488, GTK restores Wayland input).
- ID: `G5-SHELLS.3.nav.native.verify`
  Status: `blocked`
  Goal: Windows pointer after `.1.targets.verify.hosted`.
- ID: `G5-SHELLS.3.nav.x11`
  Status: `done` (1187, Xorg viewport proof).
- ID: `G5-SHELLS.3.pick.range`
  Status: `done` (1166, D489, exact wide searches).
- ID: `G5-SHELLS.3.pick.web`
  Status: `done` (`2373c618`, both renderers and keyboard).
- ID: `G5-SHELLS.3.snap.web`
  Status: `done` (`33fab3a3`, D490, same corner on both renderers).
- ID: `G5-SHELLS.3.measure.web`
  Status: `done` (`0d03d92c`, D492, exact length rounding).
- ID: `G5-SHELLS.3.measure.units`
  Status: `done` (`1e166c91`, units persist on open).
- ID: `G5-SHELLS.3.labels.web`
  Status: `done` (`4807ea1a`, D481, D493, labels clear the readout).
- ID: `G5-SHELLS.3.pick.mac`
  Status: `done` (`0d460d43`, Metal cut-edge pick).
- ID: `G5-SHELLS.3.snap.mac`
  Status: `done` (`64dce41a`, Metal vertex snap).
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
  Status: `done` (1184, Wayland labels, navigation and measurement).
- ID: `G5-SHELLS.4`
  Status: `done` (focused verification, live checks in `.10`).
  Goal: piece selection with identity, quantity, mirror, fold, side, material, layer and export labels. Edit or explain read-only fields.
- ID: `G5-SHELLS.4.list.web`
  Status: `done` (1185, Rust and worker checks).
- ID: `G5-SHELLS.4.list.native`
  Status: `done` (`de50b2c7`, D503, macOS 27.2.1 five M × 1 rows, refusal/undrafted transitions, seven hashes).
- ID: `G5-SHELLS.4.select.web`
  Status: `done` (1189, closed browser cut outline).
- ID: `G5-SHELLS.4.select.native`
  Status: `done` (1190, native outline and active row, D504 in `.10`).
- ID: `G5-SHELLS.4.labels.web`
  Status: `done` (1191, browser draft labels).
- ID: `G5-SHELLS.4.labels.native`
  Status: `done` (1192, native draft labels).
- ID: `G5-SHELLS.4.cut-plan`
  Status: `done` (1193, MCP checks the draft cut plan).
- ID: `G5-SHELLS.4.cut-plan.web`
  Status: `done` (1194, browser cut fields and fold diagnostic).
- ID: `G5-SHELLS.4.cut-plan.native`
  Status: `done` (1195, native cut fields and fold notice).
- ID: `G5-SHELLS.4.materials`
  Status: `done` (1196, D506 fixed stale book claims from `8620b30b` and the G3 summary).
- ID: `G5-SHELLS.4.materials.web`
  Status: `done` (1197, browser shows checked material or open reason).
- ID: `G5-SHELLS.4.materials.native`
  Status: `done` (1198, native shows the same checked material as web).
- ID: `G5-SHELLS.4.layer-index`
  Status: `done` (1199, layer inheritance and refusal via MCP).
- ID: `G5-SHELLS.4.layer-index.web`
  Status: `done` (1200, browser shows the checked assembly layer).
- ID: `G5-SHELLS.4.layer-index.native`
  Status: `done` (1201, native shows the checked assembly layer).
- ID: `G5-SHELLS.4.labels.export-parity`
  Status: `done` (1202, A0 PDF holds each of six skirt labels once).
- ID: `G5-SHELLS.5`
  Status: `done` (focused checks. Parity and live proof in `.9` and `.10`).
  Goal: both paths, size set, end checks, interchange modes and equivalence with bounds.
- ID: `G5-SHELLS.5.size-set`
  Status: `done` (1203, MCP size set matches release preview).
- ID: `G5-SHELLS.5.size-set.web`
  Status: `done` (1204, browser base, order and diagnostic).
- ID: `G5-SHELLS.5.size-set.native`
  Status: `done` (1205, native base, size order and diagnostic).
- ID: `G5-SHELLS.5.regenerate.web`
  Status: `done` (1206, browser regeneration and per-size seam findings).
- ID: `G5-SHELLS.5.regenerate.native`
  Status: `done` (1207, native recipe report from the current drawing).
- ID: `G5-SHELLS.5.rule-intake`
  Status: `done` (1208, D507). At 1000 mm hip, skirt `grade` measures 40 mm for XS and 45 mm for M. XS formerly refused M's declaration.
- ID: `G5-SHELLS.5.rule-evidence`
  Status: `done` (1209, D508, 16 waist findings through 780 µm. Book scopes outlines and seams).
- ID: `G5-SHELLS.5.grade.web`
  Status: `done` (1210, browser rule run and equivalence findings).
- ID: `G5-SHELLS.5.grade.native`
  Status: `done` (1211, native rule grading from the open draft).
- ID: `G5-SHELLS.5.extremes.web`
  Status: `done` (1212, browser end-size verdicts and reader evidence).
- ID: `G5-SHELLS.5.extremes.native`
  Status: `done` (1213, native end-size verdicts and reader).
- ID: `G5-SHELLS.5.output-atomicity`
  Status: `done` (1214, D509). Rule refusals for `XS Petite` stage no partial files. Prior family and digests match.
- ID: `G5-SHELLS.5.export.web`
  Status: `done` (1215, ten files match MCP). D510–D511 correct stale grading and G1 claims.
- ID: `G5-SHELLS.5.export.native`
  Status: `done` (1216, all modes, stale view and stale-save rollback).
- ID: `G5-SHELLS.6`
  Status: `in_progress`
  Goal: edit parameters, constraints and evidence with artifact effects through `sc-api` templates.
- ID: `G5-SHELLS.6.questions`
  Status: `done` (1217, typed questions and CLI parity). D512 scopes replay to session changes.
- ID: `G5-SHELLS.6.answers`
  Status: `done` (1218, typed preview matches original CLI edition).
- ID: `G5-SHELLS.6.preview.web`
  Status: `done` (1219, browser matches CLI and preserves images).
- ID: `G5-SHELLS.6.save.web`
  Status: `pending` (save the reviewed private edition).
- ID: `G5-SHELLS.7`
  Status: `pending`
  Goal: dashboard for evidence scope and export dependencies. Trace blocks to unknowns, fields and policy. Use evidence badges.
- ID: `G5-SHELLS.8`
  Status: `pending`
  Goal: wizard for profile artifacts, dialect, grading and cut/sew. Honor policy blocks, record options, preview files, show progress and cancel.
- ID: `G5-SHELLS.9`
  Status: `pending`
  Goal: prove command and agent workflow parity across UI, API and MCP on all targets.
- ID: `G5-SHELLS.10`
  Status: `pending`
  Goal: shipped pointer, key, focus and screen-reader CI. D496 (P2): two fold clicks focused macOS WebView after undrafted→drafted, retry worked. D499 (P3): QEMU reorders drags, Xorg Shift-click kept an edge highlight. Verify delivery.
  D501 (P2): Chrome lookup returned regular profile (3,889 s). D504 (P2): isolated macOS lookup took 631 s with 15 s timeout. Bound targeting and selection. D505 (P3): cached labels differ. Pin Wasm and image digests on reload.
- ID: `G5-SHELLS.11`
  Status: `pending`
  Goal: target matrix with versions, first run, installs, updates, rollback and unsupported-target diagnostics.
  D491 (P3): Chrome's `/favicon.ico` 404 needs a tab icon. D502 (P2): managed Chrome woke the off-checkout shared updater. Verify a local launch without it.
- ID: `G5-SHELLS.12`
  Status: `pending`
  Goal: language pack for units, construction and warnings. Review safety terms and coverage. Use readable tokens, verify RTL preserves grain, winding and orientation.
- ID: `G5-SHELLS.13`
  Status: `pending`
  Goal: quote pack with quantities, fabrics, graded POM, stitch, SPI, allowances, notions, version, date and style ID. Trace items to objects, block missing items and keep size-run quantities in Order.
- ID: `G5-SHELLS.14`
  Status: `pending`
  Goal: publish runnable clause checks and named blockers, then hand off to `G6-CONFORMANCE`.
## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.6.save.web` | `pending` | Save the browser edition. |

## Acceptance Checklist

### G5-SHELLS.6.preview.web

- [x] Root cause — `node target/browser_app/piece-list.C78LVUCE/check-profile-editor-preview.mjs` on prior HTML found no Factory Profile form (rc=1).
- [x] Addressed — same command previews the CLI edition, scopes invalid input and retains images (rc=0).
- [x] No regression — `node target/browser_app/piece-list.C78LVUCE/check-graded-export.mjs` matches ten MCP files and keeps the existing PDF paths (rc=0).
## Verification Log

2026-12-04 UTC: release Wasm, page harness and book pass. Live proof `.10`.
## Commit Log

Seed `0e468ab0`. STITCHCAD-G1-1219.
