# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)

## Metadata

- Tree ID: `G5-SHELLS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 G5. Requirements in §§2.8, 4.2, 7.3, 7.5, 7.6, 7.8 and ADR-0002.
- Created: `2026-09-29`
- Owner: repo-local workflow
## Goal

Build native and web UX over the Rust bus with UI↔API↔MCP parity. Reuse `G1-SLICE.13` and replace the dev viewer at parity. `G4-PROFILES.14` admits G5. G6 owns conformance and pilots, G7 release.
## Acceptance Criteria

See `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md` for the roadmap §11 clause-to-leaf table.
## Task Tree

- ID: `G5-SHELLS`
  Status: `active`
- ID: `G5-SHELLS.1`
  Status: `in_progress`
  Goal: Tauri `native-full` on Windows, macOS and Linux, with shared wgpu and chrome over `sc-api` (ADR-0002). Acceptance: one CI build per OS, enforced domain logic separation, and startup, cancellation and resource behavior per roadmap §10.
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
  Goal: G5-01 needs hosted builds and a junction test after SPINE.24 and push. Display the skirt on Windows.
- ID: `G5-SHELLS.2`
  Status: `done`
- ID: `G5-SHELLS.2.open`
  Status: `done` (`0d6bbefb`, saved revision, diagnostic and refused-image checks).
- ID: `G5-SHELLS.2.host`
  Status: `done`
  Evidence: `6e17538d`. Folder opening, both renderers and D480 passed.
- ID: `G5-SHELLS.2.export`
  Status: `done`
  Evidence: `2ec5d029`. Nine browser downloads matched native CLI bytes.
- ID: `G5-SHELLS.2.persist`
  Status: `done`
- ID: `G5-SHELLS.2.persist.image`
  Status: `done`
  Evidence: `75d927e8`. Portable images and D483.
- ID: `G5-SHELLS.2.persist.indexeddb`
  Status: `done`
  Evidence: `c7c16b16`. Restart, D482 and D484 passed.
- ID: `G5-SHELLS.2.cancel`
  Status: `done`
  Evidence: `68d9b8d9`. Canceled open kept the active project.
- ID: `G5-SHELLS.2.verify`
  Status: `done`
  Evidence: `b91325ca`. Chrome profile measured.
- ID: `G5-SHELLS.3`
  Status: `in_progress`
  Goal: shared Rust zoom, pan, fit, snap, pick, labels and measurement in user units. Acceptance: implement the book's UX through the bus at micron-scale precision (ADR-0002).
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
  Status: `done` (focused verification, live checks in `.10`).
  Goal: piece list, selection, names, multiplicity, mirroring, fold, face/wrong-side, material, layer and labels. Acceptance: editable Piece fields or reasons for read-only values, and preview labels match exports.
- ID: `G5-SHELLS.4.list.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1185. Rust and worker checks. Live proof in `.10`.
- ID: `G5-SHELLS.4.list.native`
  Status: `done`
  Evidence: `de50b2c7`, D503. macOS 27.2.1 displays five M × 1 rows, retains on refusal and clears undrafted. Seven hashes match.
- ID: `G5-SHELLS.4.select.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1189. Closed browser cut outline. Live proof in `.10`.
- ID: `G5-SHELLS.4.select.native`
  Status: `done`
  Evidence: STITCHCAD-G1-1190. Native outline and active row. D504 in `.10`.
- ID: `G5-SHELLS.4.labels.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1191. Browser draft labels. Live reload in `.10`.
- ID: `G5-SHELLS.4.labels.native`
  Status: `done`
  Evidence: STITCHCAD-G1-1192. Native draft labels. Live proof in `.10`.
- ID: `G5-SHELLS.4.cut-plan`
  Status: `done`
  Evidence: STITCHCAD-G1-1193. MCP checks the draft cut plan.
- ID: `G5-SHELLS.4.cut-plan.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1194. Browser cut fields and fold diagnostic.
- ID: `G5-SHELLS.4.cut-plan.native`
  Status: `done`
  Evidence: STITCHCAD-G1-1195. Native cut fields and fold diagnostic.
- ID: `G5-SHELLS.4.materials`
  Status: `done`
  Evidence: STITCHCAD-G1-1196. D506 fixed stale book claims from `8620b30b` and the G3 summary.
- ID: `G5-SHELLS.4.materials.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1197. Browser shows checked material or open reason.
- ID: `G5-SHELLS.4.materials.native`
  Status: `done`
  Evidence: STITCHCAD-G1-1198. Native shows the same checked material as web.
- ID: `G5-SHELLS.4.layer-index`
  Status: `done`
  Evidence: STITCHCAD-G1-1199. Saved assembly layers, inheritance and refusal verified through MCP.
- ID: `G5-SHELLS.4.layer-index.web`
  Status: `done`
  Evidence: STITCHCAD-G1-1200. Browser shows the checked assembly layer.
- ID: `G5-SHELLS.4.layer-index.native`
  Status: `done`
  Evidence: STITCHCAD-G1-1201. Native shows the checked assembly layer.
- ID: `G5-SHELLS.4.labels.export-parity`
  Status: `done`
  Evidence: STITCHCAD-G1-1202. Default A0 PDF contains the six authored skirt labels once.
- ID: `G5-SHELLS.5`
  Status: `in_progress`
  Goal: grading panel for size sets, base size, both paths, equivalence and interchange modes. Acceptance: show path, tolerance and bounded divergence. Check extreme sizes.
- ID: `G5-SHELLS.5.size-set`
  Status: `done`
  Evidence: STITCHCAD-G1-1203. MCP size set matches release preview.
- ID: `G5-SHELLS.6`
  Status: `pending`
  Goal: plain-language Profile Editor for parameters, constraints, scoped evidence and artifact effects. Map questions to parameters and diagnostic templates. Write through `sc-api`.
- ID: `G5-SHELLS.7`
  Status: `pending`
  Goal: uncertainty dashboard with evidence scope and export dependencies. Acceptance: trace blocks to unknowns, fields and policy. Derive badges from evidence.
- ID: `G5-SHELLS.8`
  Status: `pending`
  Goal: export wizard for profile artifacts, dialect, grading, cut/sew modes, policy and preview. Acceptance: honor blocks, record manifest options, preview files, report progress and cancel.
- ID: `G5-SHELLS.9`
  Status: `pending`
  Goal: prove UI↔API↔MCP parity. Each command's coverage row names all three paths. Agents complete native and web workflows on all targets. Own gaps.
- ID: `G5-SHELLS.10`
  Status: `pending`
  Goal: native pointer, key, focus and screen-reader tests in the shipped app in CI. D496 (P2): two first fold clicks after undrafted→drafted open focused the macOS WebView. Retry worked. Fix first-click delivery. D499 (P3): QEMU can reorder drag events. Xorg Shift-click kept the edge highlight. Verify native input.
  D501 (P2): Chrome lookup took 3,889 s and returned the regular profile. D504 (P2): isolated macOS app lookup timed out in 631 s despite 15 s. Verify bounded live targeting and selection. D505 (P3): cached and rebuilt label words differed. Pin Wasm and image digests on live reload.
- ID: `G5-SHELLS.11`
  Status: `pending`
  Goal: platform matrix, installation, upgrades, rollback and first run. Acceptance: record versions and limits, exercise installs and updates, diagnose unsupported targets.
  D491 (P3): supply the tab icon after Chrome's `/favicon.ico` 404. D502 (P2): managed Chrome woke its shared updater off-checkout. Verify the local launch without that side effect.
- ID: `G5-SHELLS.12`
  Status: `pending`
  Goal: reviewed language pack for units, construction and warnings. Acceptance: review safety terms and coverage, use readable tokens and verify RTL preserves grain, winding and orientation.
- ID: `G5-SHELLS.13`
  Status: `pending`
  Goal: factory quote pack with quantities, fabrics, graded POM, stitch, SPI, allowances, notions, version, date and style ID. Acceptance: trace each item to its object, diagnose missing items as blocks and keep size-run quantities in Order.
- ID: `G5-SHELLS.14`
  Status: `pending`
  Goal: publish G5 parity and platform evidence and hand off to `G6-CONFORMANCE`. Give each met clause a runnable check and each open clause a named blocker.
## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.5` | `in_progress` | Browser grading size list. |

## Acceptance Checklist

- [x] Root cause — prior pattern inspection has no size-set diagnostic (`git show 93be0e28:crates/sc-api/src/lib.rs`, `rg` rc=1).
- [x] Addressed — `release_manifest_preview_binds_declared_sizes_to_the_drawn_sample` passes (rc=0).
- [x] No regression — audit stable; invalid overrides keep the sample geometry in the MCP check (rc=0).
## Verification Log

2026-12-04 UTC: exact MCP size-set regression and book checks pass.
## Commit Log

Seed `0e468ab0`. STITCHCAD-G1-1203.
