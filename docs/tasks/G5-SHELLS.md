# G5-SHELLS: application shells & validated 2D UX (roadmap gate G5)

## Metadata

- Tree ID: `G5-SHELLS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §11 gate **G5 — Application shells & validated 2D UX** (sources: §§2.8,
  4.2, 7.3, 7.5, 7.6, 7.8 and ADR-0002)
- Created: `2026-09-29`
- Owner: repo-local workflow

## Goal
Rust bus UI↔API↔MCP parity supersedes `G1-SLICE.13` in both shells. Entry `G4-PROFILES.14`, then G6/G7.
## Acceptance Criteria
§11: `git show dcf0e2ba -- docs/tasks/G5-SHELLS.md`.
## Task Tree
- ID: `G5-SHELLS.1` `in_progress` (Tauri/wgpu, `sc-api`, ADR-0002, OS CI, §10).
- ID: `G5-SHELLS.1.host` `done` (`489f8a59`, D465–D466).
- ID: `G5-SHELLS.1.canvas` `done`
- ID: `G5-SHELLS.1.canvas.scene` `done` (`0e6c84cd`, D467–D468).
- ID: `G5-SHELLS.1.canvas.surface` `done` (`67a512e1`, D469–D471).
- ID: `G5-SHELLS.1.targets` `in_progress`
- ID: `G5-SHELLS.1.targets.build` `done` (`e15383ac`, D472).
- ID: `G5-SHELLS.1.targets.surface` `done`
- ID: `G5-SHELLS.1.targets.surface.windows` `done` (`779b502f`, D473–D475).
- ID: `G5-SHELLS.1.targets.surface.linux` `done` (`1d53e7d6`, D476–D477).
- ID: `G5-SHELLS.1.targets.verify` `blocked`
- ID: `G5-SHELLS.1.targets.verify.wayland` `done` (`692c4991`, rev 0).
- ID: `G5-SHELLS.1.targets.verify.windows` `done` (`dcf0e2ba`, D478).
- ID: `G5-SHELLS.1.targets.verify.hosted` `blocked` (Windows after SPINE.24/push).
- ID: `G5-SHELLS.2` `done`
- ID: `G5-SHELLS.2.open` `done` (`0d6bbefb`).
- ID: `G5-SHELLS.2.host` `done` (`6e17538d`, D480).
- ID: `G5-SHELLS.2.export` `done` (`2ec5d029`).
- ID: `G5-SHELLS.2.persist` `done`
- ID: `G5-SHELLS.2.persist.image` `done` (`75d927e8`, image D483).
- ID: `G5-SHELLS.2.persist.indexeddb` `done` (`c7c16b16`, restart, D482/D484).
- ID: `G5-SHELLS.2.cancel` `done` (`68d9b8d9`).
- ID: `G5-SHELLS.2.verify` `done` (`b91325ca`, Chrome).
- ID: `G5-SHELLS.3` `in_progress` (viewport, µm, ADR-0002).
- ID: `G5-SHELLS.3.nav` `in_progress`
- ID: `G5-SHELLS.3.nav.web` `done` (`e16f6cca`, D485–D486).
- ID: `G5-SHELLS.3.nav.native` `in_progress`
- ID: `G5-SHELLS.3.nav.native.controls` `done` (`83157996`, D487).
- ID: `G5-SHELLS.3.nav.native.pointer` `done` (`3fbe76a2`).
- ID: `G5-SHELLS.3.nav.native.platforms` `done` (`2526d85b`, D488 GTK Wayland).
- ID: `G5-SHELLS.3.nav.native.verify` `blocked` (Windows pointer: `.1.targets.verify.hosted`).
- ID: `G5-SHELLS.3.nav.x11` `done` (1187, Xorg viewport).
- ID: `G5-SHELLS.3.pick.range` `done` (1166, D489, exact search).
- ID: `G5-SHELLS.3.pick.web` `done` (`2373c618`).
- ID: `G5-SHELLS.3.snap.web` `done` (`33fab3a3`, D490).
- ID: `G5-SHELLS.3.measure.web` `done` (`0d03d92c`, D492).
- ID: `G5-SHELLS.3.measure.units` `done` (`1e166c91`).
- ID: `G5-SHELLS.3.labels.web` `done` (`4807ea1a`, D481/D493).
- ID: `G5-SHELLS.3.pick.mac` `done` (`0d460d43`).
- ID: `G5-SHELLS.3.snap.mac` `done` (`64dce41a`).
- ID: `G5-SHELLS.3.measure.mac` `done` (`1dbef01b`, 660.000 mm, D494).
- ID: `G5-SHELLS.3.measure.mac.units` `done` (`0c9e5188`, D495).
- ID: `G5-SHELLS.3.labels.mac` `done` (`ba150439`).
- ID: `G5-SHELLS.3.pick.linux` `done` (1179, Wayland).
- ID: `G5-SHELLS.3.snap.linux` `done` (1180).
- ID: `G5-SHELLS.3.measure.linux` `done` (1181).
- ID: `G5-SHELLS.3.measure.linux.units` `done` (1182, D500).
- ID: `G5-SHELLS.3.labels.linux` `done` (1184, Wayland).
- ID: `G5-SHELLS.4` `done` (Read-only piece fields, live `.10`).
- ID: `G5-SHELLS.4.list.web` `done` (1185).
- ID: `G5-SHELLS.4.list.native` `done` (`de50b2c7`, D503 macOS 27.2.1, 5 M × 1, refused/undrafted, 7 hashes).
- ID: `G5-SHELLS.4.select.web` `done` (1189).
- ID: `G5-SHELLS.4.select.native` `done` (1190, outline/row, D504 `.10`).
- ID: `G5-SHELLS.4.labels.web` `done` (1191).
- ID: `G5-SHELLS.4.labels.native` `done` (1192).
- ID: `G5-SHELLS.4.cut-plan` `done` (1193, MCP).
- ID: `G5-SHELLS.4.cut-plan.web` `done` (1194).
- ID: `G5-SHELLS.4.cut-plan.native` `done` (1195).
- ID: `G5-SHELLS.4.materials` `done` (1196, D506, G3/book, `8620b30b`).
- ID: `G5-SHELLS.4.materials.web` `done` (1197).
- ID: `G5-SHELLS.4.materials.native` `done` (1198).
- ID: `G5-SHELLS.4.layer-index` `done` (1199).
- ID: `G5-SHELLS.4.layer-index.web` `done` (1200).
- ID: `G5-SHELLS.4.layer-index.native` `done` (1201).
- ID: `G5-SHELLS.4.labels.export-parity` `done` (1202, six skirt labels once in A0 PDF).
- ID: `G5-SHELLS.5` `done` (Grading/interchange, proof `.9`/`.10`).
- ID: `G5-SHELLS.5.size-set` `done` (1203).
- ID: `G5-SHELLS.5.size-set.web` `done` (1204).
- ID: `G5-SHELLS.5.size-set.native` `done` (1205).
- ID: `G5-SHELLS.5.regenerate.web` `done` (1206).
- ID: `G5-SHELLS.5.regenerate.native` `done` (1207).
- ID: `G5-SHELLS.5.rule-intake` `done` (1208, D507). Hip 1000, dart XS 40/M 45 mm. XS refused M.
- ID: `G5-SHELLS.5.rule-evidence` `done` (1209, D508, 16 waist findings ≤780 µm).
- ID: `G5-SHELLS.5.grade.web` `done` (1210).
- ID: `G5-SHELLS.5.grade.native` `done` (1211).
- ID: `G5-SHELLS.5.extremes.web` `done` (1212).
- ID: `G5-SHELLS.5.extremes.native` `done` (1213).
- ID: `G5-SHELLS.5.output-atomicity` `done` (1214, D509, `XS Petite` refusal preserves family/digests).
- ID: `G5-SHELLS.5.export.web` `done` (1215, 10 files match MCP, D510–D511).
- ID: `G5-SHELLS.5.export.native` `done` (1216).
- ID: `G5-SHELLS.6` `in_review` (Parameters, constraints, evidence, effects. Proof `.9`/`.10`).
- ID: `G5-SHELLS.6.questions` `done` (1217, D512).
- ID: `G5-SHELLS.6.answers` `done` (1218).
- ID: `G5-SHELLS.6.preview.web` `done` (1219, CLI parity, images).
- ID: `G5-SHELLS.6.save.web` `done` (1220).
- ID: `G5-SHELLS.6.preview.native` `done` (1221).
- ID: `G5-SHELLS.6.save.native` `done` (1222).
- ID: `G5-SHELLS.6.editions` `done` (1223).
- ID: `G5-SHELLS.6.editions.web` `done` (1224).
- ID: `G5-SHELLS.6.editions.native` `done` (1225).
- ID: `G5-SHELLS.6.parameters` `done` (1226, 13 fields).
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
- Closed target leaves (1245–47): `git show 2aba0269:docs/tasks/G5-SHELLS.md`.
- Five closed rule-order leaves (1248–52, D515): `git show 2262fb3d:docs/tasks/G5-SHELLS.md`.
- Six closed rule leaves (1253–58): `git show 3cb17b11:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.6.evidence-boolean-scope` `done` (1259, D516 P2).
- ID: `G5-SHELLS.6.compact-task-status` `done` (1260).
- Four closed evidence citation leaves (1261–64): `git show 7614bcd2:docs/tasks/G5-SHELLS.md`.
- Six closed evidence observation leaves (1265–70): `git show 3440d24c:docs/tasks/G5-SHELLS.md`.
- Six closed evidence withdrawal leaves (1271–76): `git show a2ec32c0:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.7` `in_review` (.9/.10).
- Seven closed profile leaves (1277–83): `git show e83ce4a7:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.8` `in_review` (.9/.10).
- Eighteen closed release leaves (1284–92, 1295–1303, D517): `git show 42f25e20:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.9` `in_progress` (parity, D517 native recheck 1287).
- ID: `G5-SHELLS.9.bridge-repro` `done` (1395, D524).
- ID: `G5-SHELLS.9.draft-structure` `in_review` (D524 P1; model and inspection implemented, parity pending).
- Closed D524/D527/D529/D530 leaves (1396–1412): `git show 4e17b22f:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.9.draft-structure.edge-bindings` `in_progress` (bind piece-scoped edge references in structural ledger).
- ID: `G5-SHELLS.9.draft-structure.inventory.spread` `done` (D531, authored openings and separated runs).
- Closed inventory leaves through 1417 and D57 proof: `git show eacf035a:docs/tasks/G5-SHELLS.md`.
- D524 published model and shell leaves (1418–1423): `git show 4e17b22f:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.9.inspect` `in_progress` (API, MCP and shells).
- Closed inspect leaves (1398–1400, D525): `git show 2262fb3d:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.9.metadata` `in_progress` (atomic edits and history through adapters).
- ID: `G5-SHELLS.9.metadata.history-report` `done` (1424, D535/D536).
- ID: `G5-SHELLS.9.metadata.reflow-parity` `done` (1425, CLI/API/MCP).
- ID: `G5-SHELLS.9.metadata.dev-shell` `done` (1426, viewer edits and replay).
- ID: `G5-SHELLS.9.metadata.dev-shell.recovery` `done` (1427, D538).
- ID: `G5-SHELLS.9.metadata.stale-diagnostic` `done` (1428, D537).
- ID: `G5-SHELLS.9.matrix` `in_progress` (generated parity table and E2E).
- ID: `G5-SHELLS.9.matrix.report` `done` (1432).
- ID: `G5-SHELLS.9.matrix.book` `done` (1433, D539).
- ID: `G5-SHELLS.9.metadata.atomic-adapters` `in_progress` (persist and expose the registry's material, measurement and notch group, preview, replay and history).
- ID: `G5-SHELLS.9.metadata.atomic-adapters.material-source` `done` (1434, D540).
- ID: `G5-SHELLS.9.metadata.atomic-adapters.notch-source`
  Status: `in_progress`
  Goal: bind typed notch identity and anchor to persisted draft geometry.
- ID: `G5-SHELLS.9.metadata.atomic-adapters.notch-inspection` `done` (1435, D542).
- ID: `G5-SHELLS.9.metadata.atomic-adapters.notch-reserve` `pending` (D541). Session construction supplies an empty identity reserve. Bind a finite, nonreusing reserve before enabling AddNotch previews and commits.
- ID: `G5-SHELLS.9.matrix.build-cache` `done` (1429, D526).
- ID: `G5-SHELLS.9.matrix.cli-format` `done` (1430, D528).
- ID: `G5-SHELLS.9.matrix.cli-lint` `done` (1431, D534).
- ID: `G5-SHELLS.10` `pending` (pointer, keys, focus, access). D496 P2 macOS fold 2 clicks. D499 P3 QEMU drag, Xorg Shift-click kept edge. D501 P2 Chrome 3,889 s. D504 P2 macOS lookup 631/15 s. D505 P3 Wasm/image hashes.
- ID: `G5-SHELLS.10.panel-height` `in_review` (1393, D523).
- ID: `G5-SHELLS.10.panel-height.verify` `pending` (live resize/focus).
- ID: `G5-SHELLS.11` `pending` (targets, first run, install/update/rollback, diagnostics). D491 P3 favicon. D502 P2 Chrome updater.
- ID: `G5-SHELLS.12` `in_progress` (units, construction, alerts, review, RTL).
- ID: `G5-SHELLS.12.rtl` `done` (1318).
- ID: `G5-SHELLS.12.catalog` `in_progress` (D519 P2).
- 25 closed catalogue leaves (1319–1345, D520/D521): `git show b5f37922945a2faa45081a3c4c66fcb4216a6238:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.12.catalog.retention` `done` (1346).
- 16 closed catalogue leaves (1347–1362): `git show 41408c3860412a329931a5813672618263e17416:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.12.catalog.retention-2` `done` (1363).
- 13 closed catalogue leaves (1364–1376): `git show e365efd630b5f499accd6f30ca60981cddb15a5c:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.12.catalog.retention-3` `done` (1377).
- 7 closed catalogue leaves (1378–1384): `git show 3151a103974c45c7509e8f9dadf5f1a92d0be819:docs/tasks/G5-SHELLS.md`.
- Three closed D519 leaves (1391–92, 1394): `git show 8309331378c706b92855d8301746b68f08173028:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.12.pseudo` `done` (1324).
- ID: `G5-SHELLS.12.pseudo-checks` `done` (1325).
- ID: `G5-SHELLS.13` `done` (G5-06).
- 14 closed quote leaves (1304–1317): `git show e365efd630b5f499accd6f30ca60981cddb15a5c:docs/tasks/G5-SHELLS.md`.
- Six closed order count leaves (1385–1390, D522): `git show 3151a103974c45c7509e8f9dadf5f1a92d0be819:docs/tasks/G5-SHELLS.md`.
- ID: `G5-SHELLS.14` `pending` (G5 exit/G6 handoff).
## Current Frontier
| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `SPINE.24.conformance` | `pending` | The push cadence is due. Migrate generated outputs before publication. |
| 2 | `G5-SHELLS.9.metadata.atomic-adapters.notch-source` | `in_progress` | Carry notch records through save, reopen and drawing. |
## Acceptance Checklist
### G5-SHELLS.9.metadata.atomic-adapters.notch-inspection
- [x] Root cause — a committed typed notch was absent from draft inspection (CLI fixture rc=101). The empty default reserve separately refuses with Identity(Exhausted), D541.
- [x] Addressed — the authorized snapshot exposes exact notch ID, Piece, edge, 1/3 parameter and profile bindings across Undo/Redo (rc=0).
- [x] No regression — two MCP inspection/reflow cases and nine canonical artifact cases pass (rc=0).

D533: `git show 922331b1:docs/tasks/G5-SHELLS.md`. D535/D536: `git show 7f01d162:docs/tasks/G5-SHELLS.md`.
## Verification Log
Rule POMs open. Gauge 48/66, G5 1/6. D523 live resize awaits an unlocked macOS console and target UI runs.
## Commit Log
Seed `0e468ab0`. STITCHCAD-G1-1435.
