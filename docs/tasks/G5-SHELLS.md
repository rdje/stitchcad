# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)
- `G5-SHELLS` · `active` · Owner: repo-local workflow · Created: `2026-09-29` · `ROADMAP.md` §11 G5, §§2.8, 4.2, 7.3, 7.5, 7.6, 7.8 and ADR-0002
## Goal
UI↔API↔MCP parity over the Rust bus replaces `G1-SLICE.13` in both shells. Entry `G4-PROFILES.14`, then G6 lab/pilots and G7 release.
## Acceptance Criteria
§11 clause table in `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md`.
## Task Tree
- ID: `G5-SHELLS.1`
  Status: `in_progress` (Tauri/wgpu, `sc-api` boundaries, ADR-0002, OS CI, §10 budgets).
- ID: `G5-SHELLS.1.host` `done` (`489f8a59`, macOS, D465–D466).
- ID: `G5-SHELLS.1.canvas` `done`
- ID: `G5-SHELLS.1.canvas.scene` `done` (`0e6c84cd`, D467–D468).
- ID: `G5-SHELLS.1.canvas.surface` `done` (`67a512e1`, D469–D471).
- ID: `G5-SHELLS.1.targets`
  Status: `in_progress`
- ID: `G5-SHELLS.1.targets.build` `done` (`e15383ac`, D472).
- ID: `G5-SHELLS.1.targets.surface` `done`
- ID: `G5-SHELLS.1.targets.surface.windows` `done` (`779b502f`, D473–D475).
- ID: `G5-SHELLS.1.targets.surface.linux` `done` (`1d53e7d6`, D476–D477).
- ID: `G5-SHELLS.1.targets.verify`
  Status: `blocked`
- ID: `G5-SHELLS.1.targets.verify.wayland` `done` (`692c4991`, revision 0).
- ID: `G5-SHELLS.1.targets.verify.windows` `done` (`dcf0e2ba`, D478).
- ID: `G5-SHELLS.1.targets.verify.hosted`
  Status: `blocked` (Windows after SPINE.24/push).
- ID: `G5-SHELLS.2` `done`
- ID: `G5-SHELLS.2.open` `done` (`0d6bbefb`, revision/refused image).
- ID: `G5-SHELLS.2.host` `done` (`6e17538d`, both renderers, D480).
- ID: `G5-SHELLS.2.export` `done` (`2ec5d029`, CLI parity).
- ID: `G5-SHELLS.2.persist` `done`
- ID: `G5-SHELLS.2.persist.image` `done` (`75d927e8`, image D483).
- ID: `G5-SHELLS.2.persist.indexeddb` `done` (`c7c16b16`, restart, D482/D484).
- ID: `G5-SHELLS.2.cancel` `done` (`68d9b8d9`).
- ID: `G5-SHELLS.2.verify` `done` (`b91325ca`, Chrome).
- ID: `G5-SHELLS.3`
  Status: `in_progress` (viewport, µm, ADR-0002).
- ID: `G5-SHELLS.3.nav`
  Status: `in_progress`
- ID: `G5-SHELLS.3.nav.web` `done` (`e16f6cca`, D485–D486).
- ID: `G5-SHELLS.3.nav.native`
  Status: `in_progress`
- ID: `G5-SHELLS.3.nav.native.controls` `done` (`83157996`, macOS toolbar, D487).
- ID: `G5-SHELLS.3.nav.native.pointer` `done` (`3fbe76a2`, macOS gestures).
- ID: `G5-SHELLS.3.nav.native.platforms` `done` (`2526d85b`, D488 GTK Wayland).
- ID: `G5-SHELLS.3.nav.native.verify`
  Status: `blocked` (Windows pointer after `.1.targets.verify.hosted`).
- ID: `G5-SHELLS.3.nav.x11` `done` (1187, Xorg viewport).
- ID: `G5-SHELLS.3.pick.range` `done` (1166, D489, exact search).
- ID: `G5-SHELLS.3.pick.web` `done` (`2373c618`, both renderers and keyboard).
- ID: `G5-SHELLS.3.snap.web` `done` (`33fab3a3`, D490, renderer corner parity).
- ID: `G5-SHELLS.3.measure.web` `done` (`0d03d92c`, D492, exact length rounding).
- ID: `G5-SHELLS.3.measure.units` `done` (`1e166c91`, units persist).
- ID: `G5-SHELLS.3.labels.web` `done` (`4807ea1a`, D481/D493, labels clear readout).
- ID: `G5-SHELLS.3.pick.mac` `done` (`0d460d43`, Metal cut-edge pick).
- ID: `G5-SHELLS.3.snap.mac` `done` (`64dce41a`, Metal vertex snap).
- ID: `G5-SHELLS.3.measure.mac` `done` (`1dbef01b`, 660.000 mm fold, D494 lock).
- ID: `G5-SHELLS.3.measure.mac.units` `done` (`0c9e5188`, D495 Metal units/fit).
- ID: `G5-SHELLS.3.labels.mac` `done` (`ba150439`, labels at both sizes).
- ID: `G5-SHELLS.3.pick.linux` `done` (1179, GTK Wayland cut-edge pick).
- ID: `G5-SHELLS.3.snap.linux` `done` (1180, GTK Shift-click cut vertex).
- ID: `G5-SHELLS.3.measure.linux` `done` (1181, GTK reuses exact formatter).
- ID: `G5-SHELLS.3.measure.linux.units` `done` (1182, D500, Wayland inline units).
- ID: `G5-SHELLS.3.labels.linux` `done` (1184, Wayland labels/nav/measurement).
- ID: `G5-SHELLS.4` `done` (Identity, cut plan, materials, layers, labels. Edit or explain read-only. Live `.10`).
- ID: `G5-SHELLS.4.list.web` `done` (1185, Rust/worker).
- ID: `G5-SHELLS.4.list.native` `done` (`de50b2c7`, D503 macOS 27.2.1, 5 M × 1, refused/undrafted, 7 hashes).
- ID: `G5-SHELLS.4.select.web` `done` (1189, outline).
- ID: `G5-SHELLS.4.select.native` `done` (1190, outline/row, D504 `.10`).
- ID: `G5-SHELLS.4.labels.web` `done` (1191, draft labels).
- ID: `G5-SHELLS.4.labels.native` `done` (1192, draft labels).
- ID: `G5-SHELLS.4.cut-plan` `done` (1193, MCP).
- ID: `G5-SHELLS.4.cut-plan.web` `done` (1194, fields/fold diagnostic).
- ID: `G5-SHELLS.4.cut-plan.native` `done` (1195, fields/fold notice).
- ID: `G5-SHELLS.4.materials` `done` (1196, D506, book/G3 claims, `8620b30b`).
- ID: `G5-SHELLS.4.materials.web` `done` (1197, state).
- ID: `G5-SHELLS.4.materials.native` `done` (1198, parity).
- ID: `G5-SHELLS.4.layer-index` `done` (1199, MCP layer inheritance/refusal).
- ID: `G5-SHELLS.4.layer-index.web` `done` (1200).
- ID: `G5-SHELLS.4.layer-index.native` `done` (1201).
- ID: `G5-SHELLS.4.labels.export-parity` `done` (1202, six skirt labels once in A0 PDF).
- ID: `G5-SHELLS.5` `done` (Size set, two grading paths, bounds and interchange. Proof `.9`/`.10`).
- ID: `G5-SHELLS.5.size-set` `done` (1203, MCP/release parity).
- ID: `G5-SHELLS.5.size-set.web` `done` (1204, base/order/diagnostic).
- ID: `G5-SHELLS.5.size-set.native` `done` (1205, base/order/diagnostic).
- ID: `G5-SHELLS.5.regenerate.web` `done` (1206, seam findings).
- ID: `G5-SHELLS.5.regenerate.native` `done` (1207, recipe on open drawing).
- ID: `G5-SHELLS.5.rule-intake` `done` (1208, D507). Hip 1000, dart XS 40/M 45 mm. XS refused M declaration.
- ID: `G5-SHELLS.5.rule-evidence` `done` (1209, D508, 16 waist findings to 780 µm, chapter scope).
- ID: `G5-SHELLS.5.grade.web` `done` (1210, rules and equivalence).
- ID: `G5-SHELLS.5.grade.native` `done` (1211, rules on open draft).
- ID: `G5-SHELLS.5.extremes.web` `done` (1212, end verdicts/reader).
- ID: `G5-SHELLS.5.extremes.native` `done` (1213, end verdicts/reader).
- ID: `G5-SHELLS.5.output-atomicity` `done` (1214, D509, `XS Petite` refusal preserves family/digests).
- ID: `G5-SHELLS.5.export.web` `done` (1215, ten files match MCP, D510–D511 claims).
- ID: `G5-SHELLS.5.export.native` `done` (1216, all modes, stale view/save rollback).
- ID: `G5-SHELLS.6`
  Status: `in_review` (Parameters, constraints, evidence and effects in both shells. Proof `.9`/`.10`).
- ID: `G5-SHELLS.6.questions` `done` (1217, CLI parity/D512).
- ID: `G5-SHELLS.6.answers` `done` (1218).
- ID: `G5-SHELLS.6.preview.web` `done` (1219, CLI parity, images).
- ID: `G5-SHELLS.6.save.web` `done` (1220).
- ID: `G5-SHELLS.6.preview.native` `done` (1221).
- ID: `G5-SHELLS.6.save.native` `done` (1222).
- ID: `G5-SHELLS.6.editions` `done` (1223).
- ID: `G5-SHELLS.6.editions.web` `done` (1224).
- ID: `G5-SHELLS.6.editions.native` `done` (1225).
- ID: `G5-SHELLS.6.parameters` `done` (1226, 13 MCP fields).
- ID: `G5-SHELLS.6.parameter-preview` `done` (1227).
- ID: `G5-SHELLS.6.parameter-preview.web` `done` (1228).
- ID: `G5-SHELLS.6.parameter-save.web` `done` (1229).
- ID: `G5-SHELLS.6.parameter-preview.native` `done` (1231).
- ID: `G5-SHELLS.6.parameter-save.native` `done` (1232).
- ID: `G5-SHELLS.6.parameter-add.web` `done` (1233).
- ID: `G5-SHELLS.6.parameter-add.native` `done` (1234).
- ID: `G5-SHELLS.6.parameter-notch.web` `done` (1235, notches/D514).
- ID: `G5-SHELLS.6.parameter-notch.native` `done` (1236).
- ID: `G5-SHELLS.6.parameter-pair.web` `done` (1237).
- ID: `G5-SHELLS.6.parameter-pair.native` `done` (1238).
- ID: `G5-SHELLS.6.parameter-pens.web` `done` (1239).
- ID: `G5-SHELLS.6.parameter-pens.native` `done` (1240).
- ID: `G5-SHELLS.6.parameter-options.web` `done` (1241).
- ID: `G5-SHELLS.6.parameter-options.native` `done` (1242).
- ID: `G5-SHELLS.6.parameter-numbers.web` `done` (1243).
- ID: `G5-SHELLS.6.parameter-numbers.native` `done` (1244).
- ID: `G5-SHELLS.6.targets` `done` (1245).
- ID: `G5-SHELLS.6.targets.web` `done` (1246).
- ID: `G5-SHELLS.6.targets.native` `done` (1247).
- ID: `G5-SHELLS.6.rules` `done` (1248, ordered rule preview).
- ID: `G5-SHELLS.6.rule-order` `done` (1249, exact rules by ID).
- ID: `G5-SHELLS.6.rule-labels` `done` (1250, D515 notch rule labels).
- ID: `G5-SHELLS.6.rule-order.web` `done` (1251).
- ID: `G5-SHELLS.6.rule-order.native` `done` (1252).
- ID: `G5-SHELLS.6.rule-requirement` `done` (1253).
- ID: `G5-SHELLS.6.rule-requirement.web` `done` (1254).
- ID: `G5-SHELLS.6.rule-requirement.native` `done` (1255).
- ID: `G5-SHELLS.6.rule-limit` `done` (1256).
- ID: `G5-SHELLS.6.rule-limit.web` `done` (1257).
- ID: `G5-SHELLS.6.rule-limit.native` `done` (1258).
- ID: `G5-SHELLS.6.evidence-boolean-scope` `done` (1259, D516 P2, domain scope).
- ID: `G5-SHELLS.6.compact-task-status` `done` (1260, status compaction under line cap).
- ID: `G5-SHELLS.6.evidence-candidates` `done` (1261).
- ID: `G5-SHELLS.6.evidence-citations` `done` (1262).
- ID: `G5-SHELLS.6.evidence-citations.web` `done` (1263).
- ID: `G5-SHELLS.6.evidence-citations.native` `done` (1264).
- ID: `G5-SHELLS.6.evidence-observation` `done` (1265).
- ID: `G5-SHELLS.6.evidence-observation.save` `done` (1266).
- ID: `G5-SHELLS.6.evidence-observation.web` `done` (1267).
- ID: `G5-SHELLS.6.evidence-observation.web.save` `done` (1268).
- ID: `G5-SHELLS.6.evidence-observation.native` `done` (1269).
- ID: `G5-SHELLS.6.evidence-observation.native.save` `done` (1270).
- ID: `G5-SHELLS.6.evidence-withdrawal` `done` (1271).
- ID: `G5-SHELLS.6.evidence-withdrawal.save` `done` (1272).
- ID: `G5-SHELLS.6.evidence-withdrawal.web` `done` (1273).
- ID: `G5-SHELLS.6.evidence-withdrawal.web.save` `done` (1274).
- ID: `G5-SHELLS.6.evidence-withdrawal.native` `done` (1275).
- ID: `G5-SHELLS.6.evidence-withdrawal.native.save` `done` (1276).
- ID: `G5-SHELLS.7`
  Status: `in_review` (.9/.10).
- ID: `G5-SHELLS.7.profile` `done` (1277).
- ID: `G5-SHELLS.7.policy` `done` (1278).
- ID: `G5-SHELLS.7.policy.geometry` `done` (1279).
- ID: `G5-SHELLS.7.web` `done` (1280).
- ID: `G5-SHELLS.7.web.policy` `done` (1281).
- ID: `G5-SHELLS.7.native` `done` (1282).
- ID: `G5-SHELLS.7.native.policy` `done` (1283).
- ID: `G5-SHELLS.8`
  Status: `in_review` (.9/.10).
- ID: `G5-SHELLS.8.web.draft` `done` (1284, D517 P2).
- ID: `G5-SHELLS.8.web.hpgl` `done` (1285).
- ID: `G5-SHELLS.8.web.pdf` `done` (1286).
- ID: `G5-SHELLS.8.native.draft` `done` (1287).
- ID: `G5-SHELLS.8.native.hpgl` `done` (1288).
- ID: `G5-SHELLS.8.native.pdf` `done` (1289).
- ID: `G5-SHELLS.8.web.preflight` `done` (1290).
- ID: `G5-SHELLS.8.native.preflight` `done` (1291).
- ID: `G5-SHELLS.8.web.cancel` `done` (1292).
- ID: `G5-SHELLS.8.native.cancel` `done` (1296).
- ID: `G5-SHELLS.8.native.cancel.worker` `done` (1295).
- ID: `G5-SHELLS.8.web.manifest` `done` (1297).
- ID: `G5-SHELLS.8.native.manifest` `done` (1298).
- ID: `G5-SHELLS.8.web.prepare` `done` (1299).
- ID: `G5-SHELLS.8.native.prepare` `done` (1300).
- ID: `G5-SHELLS.8.web.package` `done` (1301).
- ID: `G5-SHELLS.8.web.multi` `done` (1302).
- ID: `G5-SHELLS.8.native.multi` `done` (1303).
- ID: `G5-SHELLS.9`
  Status: `pending` (parity. D517 native recheck 1287).
- ID: `G5-SHELLS.10`
  Status: `pending` (pointer, keys, focus, access). D496 P2 macOS first fold two clicks. D499 P3 QEMU drags, Xorg Shift-click kept edge. D501 P2 Chrome 3,889 s; D504 P2 macOS lookup 631 vs 15 s. D505 P3 Wasm/image hashes.
- ID: `G5-SHELLS.11`
  Status: `pending` (targets, first run, install/update/rollback, diagnostics). D491 P3 favicon. D502 P2 Chrome updater.
- ID: `G5-SHELLS.12`
  Status: `in_progress` (units, construction, alerts, review, RTL).
- ID: `G5-SHELLS.12.rtl` `done` (1318).
- ID: `G5-SHELLS.12.catalog` `in_progress` (D519 P2, Fluent source and lint).
- ID: `G5-SHELLS.12.catalog.native` `done` (1319).
- ID: `G5-SHELLS.12.catalog.web` `done` (1320, D520 stale README denied apps; launch guides linked).
- ID: `G5-SHELLS.12.catalog.quote` `done` (1321).
- ID: `G5-SHELLS.12.catalog.lint` `pending`.
- ID: `G5-SHELLS.13`
  Status: `in_review` (G5-06, .9/.10. Order counts open).
- ID: `G5-SHELLS.13.inventory` `done` (1304).
- ID: `G5-SHELLS.13.pom` `done` (1305).
- ID: `G5-SHELLS.13.pom.metadata` `done` (1306).
- ID: `G5-SHELLS.13.sewing` `done` (1307).
- ID: `G5-SHELLS.13.allowances` `done` (1308).
- ID: `G5-SHELLS.13.notions` `done` (1309).
- ID: `G5-SHELLS.13.identity` `done` (1310).
- ID: `G5-SHELLS.13.readiness` `done` (1311).
- ID: `G5-SHELLS.13.export` `done` (1312).
- ID: `G5-SHELLS.13.format` `done` (1313).
- ID: `G5-SHELLS.13.web.preview` `done` (1314).
- ID: `G5-SHELLS.13.web.save` `done` (1315).
- ID: `G5-SHELLS.13.native.preview` `done` (1316).
- ID: `G5-SHELLS.13.native.save` `done` (1317).
- ID: `G5-SHELLS.14`
  Status: `pending` (exit checks and G6 handoff).
## Current Frontier
| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `G5-SHELLS.12.catalog.lint` | `pending` | Quote text lint. |
## Acceptance Checklist
### G5-SHELLS.12.catalog.quote
- [x] Root cause — old report ignored catalogue mutation (rc=1).
- [x] Addressed — `check-fluent-quote-report.cjs`, exact units and blockers (rc=0).
- [x] No regression — quote flows and census (rc=0).
## Verification Log
Rule POMs open.
## Commit Log
Seed `0e468ab0`. STITCHCAD-G1-1321.
