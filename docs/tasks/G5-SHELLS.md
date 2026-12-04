# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)
## Metadata
- Tree ID: `G5-SHELLS` · Status: `active`
- Roadmap: `ROADMAP.md` §11 G5, §§2.8, 4.2, 7.3, 7.5, 7.6, 7.8 and ADR-0002 · Created: `2026-09-29` · Owner: repo-local workflow
## Goal
Native/browser shells use the Rust bus and replace `G1-SLICE.13` at UI↔API↔MCP parity. `G4-PROFILES.14` admits G5. G6 lab/pilots, G7 release.
## Acceptance Criteria
§11 clause table in `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md`.
## Task Tree
- ID: `G5-SHELLS.1`
  Status: `in_progress` (Tauri/wgpu, `sc-api` boundaries, ADR-0002, OS CI, §10 budgets).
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
  Status: `blocked` (Windows display, hosted builds and junction after SPINE.24/push).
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
  Status: `done` (`75d927e8`, image D483).
- ID: `G5-SHELLS.2.persist.indexeddb`
  Status: `done` (`c7c16b16`, restart, D482/D484).
- ID: `G5-SHELLS.2.cancel`
  Status: `done` (`68d9b8d9`, cancel kept the project).
- ID: `G5-SHELLS.2.verify`
  Status: `done` (`b91325ca`, Chrome profile measured).
- ID: `G5-SHELLS.3`
  Status: `in_progress` (viewport and µm measurements over the bus, ADR-0002).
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
  Status: `done` (`2526d85b`, D488, GTK Wayland input).
- ID: `G5-SHELLS.3.nav.native.verify`
  Status: `blocked` (Windows pointer after `.1.targets.verify.hosted`).
- ID: `G5-SHELLS.3.nav.x11`
  Status: `done` (1187, Xorg viewport).
- ID: `G5-SHELLS.3.pick.range`
  Status: `done` (1166, D489, exact search).
- ID: `G5-SHELLS.3.pick.web`
  Status: `done` (`2373c618`, both renderers and keyboard).
- ID: `G5-SHELLS.3.snap.web`
  Status: `done` (`33fab3a3`, D490, renderer corner parity).
- ID: `G5-SHELLS.3.measure.web`
  Status: `done` (`0d03d92c`, D492, exact length rounding).
- ID: `G5-SHELLS.3.measure.units`
  Status: `done` (`1e166c91`, units persist).
- ID: `G5-SHELLS.3.labels.web`
  Status: `done` (`4807ea1a`, D481/D493, labels clear readout).
- ID: `G5-SHELLS.3.pick.mac`
  Status: `done` (`0d460d43`, Metal cut-edge pick).
- ID: `G5-SHELLS.3.snap.mac`
  Status: `done` (`64dce41a`, Metal vertex snap).
- ID: `G5-SHELLS.3.measure.mac`
  Status: `done` (`1dbef01b`, 660.000 mm fold, D494 lock).
- ID: `G5-SHELLS.3.measure.mac.units`
  Status: `done` (`0c9e5188`, D495, Metal units/fit clearance).
- ID: `G5-SHELLS.3.labels.mac`
  Status: `done` (`ba150439`, labels at both sizes).
- ID: `G5-SHELLS.3.pick.linux`
  Status: `done` (1179, GTK Wayland cut-edge pick).
- ID: `G5-SHELLS.3.snap.linux`
  Status: `done` (1180, GTK Shift-click cut vertex).
- ID: `G5-SHELLS.3.measure.linux`
  Status: `done` (1181, GTK reuses exact formatter).
- ID: `G5-SHELLS.3.measure.linux.units`
  Status: `done` (1182, D500, Wayland inline units).
- ID: `G5-SHELLS.3.labels.linux`
  Status: `done` (1184, Wayland labels, nav, measurement).
- ID: `G5-SHELLS.4`
  Status: `done` (identity, count, mirror, fold, side, material, layer and export labels. Edit or explain read-only. Live `.10`).
- ID: `G5-SHELLS.4.list.web`
  Status: `done` (1185, Rust/worker checks).
- ID: `G5-SHELLS.4.list.native`
  Status: `done` (`de50b2c7`, D503 macOS 27.2.1, five M × 1, refused/undrafted, seven hashes).
- ID: `G5-SHELLS.4.select.web`
  Status: `done` (1189, closed outline).
- ID: `G5-SHELLS.4.select.native`
  Status: `done` (1190, outline/row, D504 `.10`).
- ID: `G5-SHELLS.4.labels.web`
  Status: `done` (1191, draft labels).
- ID: `G5-SHELLS.4.labels.native`
  Status: `done` (1192, draft labels).
- ID: `G5-SHELLS.4.cut-plan`
  Status: `done` (1193, MCP cut-plan checks).
- ID: `G5-SHELLS.4.cut-plan.web`
  Status: `done` (1194, cut fields and fold diagnostic).
- ID: `G5-SHELLS.4.cut-plan.native`
  Status: `done` (1195, cut fields and fold notice).
- ID: `G5-SHELLS.4.materials`
  Status: `done` (1196, D506, book/G3 claims, `8620b30b`).
- ID: `G5-SHELLS.4.materials.web`
  Status: `done` (1197, web material state).
- ID: `G5-SHELLS.4.materials.native`
  Status: `done` (1198, material parity).
- ID: `G5-SHELLS.4.layer-index`
  Status: `done` (1199, MCP layer inheritance/refusal).
- ID: `G5-SHELLS.4.layer-index.web`
  Status: `done` (1200, checked layer).
- ID: `G5-SHELLS.4.layer-index.native`
  Status: `done` (1201, checked layer).
- ID: `G5-SHELLS.4.labels.export-parity`
  Status: `done` (1202, six skirt labels once in A0 PDF).
- ID: `G5-SHELLS.5`
  Status: `done` (size set, end checks, interchange, two grading paths and bounds. Proof `.9`/`.10`).
- ID: `G5-SHELLS.5.size-set`
  Status: `done` (1203, MCP/release size-set parity).
- ID: `G5-SHELLS.5.size-set.web`
  Status: `done` (1204, base/order/diagnostic).
- ID: `G5-SHELLS.5.size-set.native`
  Status: `done` (1205, base/order/diagnostic).
- ID: `G5-SHELLS.5.regenerate.web`
  Status: `done` (1206, regeneration/seam findings).
- ID: `G5-SHELLS.5.regenerate.native`
  Status: `done` (1207, native recipe on open drawing).
- ID: `G5-SHELLS.5.rule-intake`
  Status: `done` (1208, D507). Hip 1000, XS dart 40 mm, M 45 mm. XS refused M’s prior declaration.
- ID: `G5-SHELLS.5.rule-evidence`
  Status: `done` (1209, D508, 16 waist findings through 780 µm, chapter scope).
- ID: `G5-SHELLS.5.grade.web`
  Status: `done` (1210, rules and equivalence).
- ID: `G5-SHELLS.5.grade.native`
  Status: `done` (1211, rules on open draft).
- ID: `G5-SHELLS.5.extremes.web`
  Status: `done` (1212, end verdicts/reader).
- ID: `G5-SHELLS.5.extremes.native`
  Status: `done` (1213, end verdicts/reader).
- ID: `G5-SHELLS.5.output-atomicity`
  Status: `done` (1214, D509, `XS Petite` refusal keeps family/digests).
- ID: `G5-SHELLS.5.export.web`
  Status: `done` (1215, ten files match MCP, D510–D511 claims).
- ID: `G5-SHELLS.5.export.native`
  Status: `done` (1216, all modes, stale view and stale-save rollback).
- ID: `G5-SHELLS.6`
  Status: `in_progress` (edit parameters, constraints and evidence with artifact effects through `sc-api` templates).
- ID: `G5-SHELLS.6.questions`
  Status: `done` (1217, CLI parity/D512).
- ID: `G5-SHELLS.6.answers`
  Status: `done` (1218, typed CLI parity).
- ID: `G5-SHELLS.6.preview.web`
  Status: `done` (1219, CLI parity, images).
- ID: `G5-SHELLS.6.save.web`
  Status: `done` (1220, exact bytes/version refusal).
- ID: `G5-SHELLS.6.preview.native`
  Status: `done` (1221, parity, optional drawing).
- ID: `G5-SHELLS.6.save.native`
  Status: `done` (1222, exact save/rollback).
- ID: `G5-SHELLS.6.editions`
  Status: `done` (1223, checked MCP editions).
- ID: `G5-SHELLS.6.editions.web`
  Status: `done` (1224, exact numbers, stable image).
- ID: `G5-SHELLS.6.editions.native`
  Status: `done` (1225, exact read/stale refusal).
- ID: `G5-SHELLS.6.parameters`
  Status: `done` (1226, 13 MCP fields).
- ID: `G5-SHELLS.6.parameter-preview`
  Status: `done` (1227, typed edit and verdicts).
- ID: `G5-SHELLS.6.parameter-preview.web`
  Status: `done` (1228, scalar preview).
- ID: `G5-SHELLS.6.parameter-save.web`
  Status: `done` (1229, exact save).
- ID: `G5-SHELLS.6.parameter-preview.native`
  Status: `done` (1231, scalar preview).
- ID: `G5-SHELLS.6.parameter-save.native`
  Status: `done` (1232, exact save).
- ID: `G5-SHELLS.6.parameter-add.web`
  Status: `done` (1233, add scalars).
- ID: `G5-SHELLS.6.parameter-add.native`
  Status: `done` (1234, add scalars).
- ID: `G5-SHELLS.6.parameter-notch.web`
  Status: `done` (1235, notches/D514).
- ID: `G5-SHELLS.6.parameter-notch.native`
  Status: `done` (1236, notches).
- ID: `G5-SHELLS.6.parameter-pair.web`
  Status: `done` (1237, shrinkage).
- ID: `G5-SHELLS.6.parameter-pair.native`
  Status: `done` (1238, shrinkage).
- ID: `G5-SHELLS.6.parameter-pens.web`
  Status: `done` (1239, exact pens).
- ID: `G5-SHELLS.6.parameter-pens.native`
  Status: `done` (1240, exact pens).
- ID: `G5-SHELLS.6.parameter-options.web`
  Status: `done` (1241, allowed values).
- ID: `G5-SHELLS.6.parameter-options.native`
  Status: `done` (1242, allowed values).
- ID: `G5-SHELLS.6.parameter-numbers.web`
  Status: `done` (1243, numeric domains).
- ID: `G5-SHELLS.6.parameter-numbers.native`
  Status: `done` (1244, numeric domains).
- ID: `G5-SHELLS.6.targets`
  Status: `done` (1245, typed target preview).
- ID: `G5-SHELLS.6.targets.web`
  Status: `done` (1246, review and save).
- ID: `G5-SHELLS.6.targets.native`
  Status: `done` (1247, review and save).
- ID: `G5-SHELLS.6.rules`
  Status: `done` (1248, ordered rule preview).
- ID: `G5-SHELLS.6.rule-order`
  Status: `done` (1249, retain exact rules by ID).
- ID: `G5-SHELLS.6.rule-labels`
  Status: `done` (1250, D515 notch rule labels).
- ID: `G5-SHELLS.6.rule-order.web`
  Status: `done` (1251, order and removal).
- ID: `G5-SHELLS.6.rule-order.native`
  Status: `done` (1252, retained rules).
- ID: `G5-SHELLS.6.rule-requirement`
  Status: `done` (1253, guided choice rule preview).
- ID: `G5-SHELLS.6.rule-requirement.web`
  Status: `done` (1254, choice rules).
- ID: `G5-SHELLS.6.rule-requirement.native`
  Status: `done` (1255, choice rules).
- ID: `G5-SHELLS.6.rule-limit`
  Status: `done` (1256, exact limit preview).
- ID: `G5-SHELLS.6.rule-limit.web`
  Status: `done` (1257, length limits).
- ID: `G5-SHELLS.6.rule-limit.native`
  Status: `done` (1258, length limits).
- ID: `G5-SHELLS.6.evidence-boolean-scope`
  Status: `pending` (D516 P2). False-only domains accept true evidence. `target/tmp/check-boolean-evidence-domain.py --save-probe` rc0; `--fixed` rc1.
- ID: `G5-SHELLS.7`
  Status: `pending` (evidence/export dashboard badges. Trace blocks to unknowns, fields and policy).
- ID: `G5-SHELLS.8`
  Status: `pending` (export wizard: formats, grading, cut/sew, blocks, settings, preview, progress and cancel).
- ID: `G5-SHELLS.9`
  Status: `pending` (UI/API/MCP command and agent parity on all targets).
- ID: `G5-SHELLS.10`
  Status: `pending` (pointer, keys, focus, access). D496 P2 macOS first fold two clicks. D499 P3 QEMU drags, Xorg Shift-click kept edge. D501 P2 Chrome 3,889 s; D504 P2 macOS lookup 631 vs 15 s. D505 P3 Wasm/image hashes.
- ID: `G5-SHELLS.11`
  Status: `pending` (targets, first run, install/update/rollback, diagnostics). D491 P3 favicon missing. D502 P2 off-checkout Chrome updater woke. Local launch.
- ID: `G5-SHELLS.12`
  Status: `pending` (localize units, construction and alerts. Check safety, coverage and RTL grain/winding/orientation).
- ID: `G5-SHELLS.13`
  Status: `pending` (quote pack: quantities, fabric, graded POM, stitch/SPI, allowances, notions, version/date/style. Trace and block gaps. Order counts).
- ID: `G5-SHELLS.14`
  Status: `pending` (clause checks, blockers, G6 handoff).
## Current Frontier
| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.6.evidence-boolean-scope` | `pending` | Fix D516 before evidence selection. |
## Acceptance Checklist
### G5-SHELLS.6.rule-limit.native
- [x] Root cause — `node target/tmp/native-piece-check.eaEVrbZO/check-profile-rule-limit.cjs target/tmp/before-profile-rule-limit-native.tsx` lacked length fields (rc=1).
- [x] Addressed — same Node probe and exact `canvas::project_tests::profile_edition_save_uses_the_open_project_and_rolls_back_a_refusal` verify exact saved bounds (rc=0).
- [x] No regression — desktop build, choice/saved rules, mdBook and censuses pass (rc=0).
## Verification Log
2026-12-04 UTC. Desktop length, disk and book pass.
## Commit Log
Seed `0e468ab0`. STITCHCAD-G1-1258.
