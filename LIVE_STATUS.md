# LIVE_STATUS.md — authoritative live progress tracker

Rows use ONLY these four states: **Done · Mostly Done · In Progress · Not Started**.
Review and update before every commit whenever actual closure or remaining scope changes;
summarize the snapshot in every commit-workflow completion message.

Detail lives elsewhere on purpose: leaf-level state in `docs/tasks/`, the defect census in
`docs/tasks/PLANNING.md`, the execution order in `docs/TASK_TREE.md`, history in `CHANGELOG.md`.
Notes cells here stay short — this is a bounded snapshot, not a journal.

| Area | Status | Notes |
| --- | --- | --- |
| Discipline spine (bedrock 0.6.1) | Done | memory · task-trees · commit workflow · doctrine gates (`make gate`) · probe suites (`make probes`) · mdBook |
| Roadmap → task-trees (`PLANNING`) | Done | The coverage census finds all 10 lanes in 13 trees with 20 evidence siblings. Zero unowned lanes, orphans or dead links. |
| Repo identity & policy (`SPINE`) | In Progress | GitHub About verified and 1550 archive records recover. The audited candidate excludes 20 embedded output objects. Rust checks passed on a47536a2. Full probes and hosted CI remain open. |
| Adopted policy set | Done | README/claim policies and non-book containment enforced. Director2026-11-04 removes all book size/growth limits;structural checks remain |
| Defect census | In Progress | D156 audits deferred;D223/D263 owned;D285 reopen owned;D250/D293–D299/D303–D333/D335–D386 fixed;D334 P2 scheduled;D300 scope corrected;D302 recurrence fixed0767;D387 ruled2026-11-06:input checks on hold;D390 fixed0980;D391 fixed0981;D301 paired P1 owned |
| G0 — product & semantic contract | Mostly Done | Contract reviewed; D239 detached-approval boundary adopted and checked. Evaluation-seat exception remains; human closure **unapproved**. Exit census18 met/1 not met |
| G1 — executable architecture slice | Mostly Done | Exit reviewed7/7 clauses,each with stated limits;human closure unapproved. Canvas verdict scoped to macOS. Inputs/numeric/schemas;audit/undo/progress/cancel;scalar execution reviewed. Local0645/0654 and hosted224a9805 scoped |
| G2 — correct 2D slice | In Progress | Exit7/8 clauses. The paper scale check and the post-fix R13 reader audit remain open. |
| G3 — construction & grading | Mostly Done | Exit10/11 clauses. Every garment drafts,grades and exports. G3-05 is parked with commercial CAD. FreeSewing reference blocks follow G6 |
| G4 — profiles & uncertainty | In Progress | Exit reviewed at 5/8. G5 can use the verified profile model. Hosted oracle, physical plotter reference and sewing-expert session remain. |
| G5 — shells & validated 2D UX | In Progress | Exit 1/6. Typed material edits survive reopen and typed notch inspection reports exact anchors. Full metadata groups, live UI and Windows remain open. |
| G6 — conformance lab & reliability | Not Started | 10 leaves: DXF import + loss report, receiver validation, plotter, pilot loop, reliability matrix, fuzzing |
| G7 — scoped production declaration | Not Started | 7 leaves: independent review, envelope statement, semver policy, upgrade/rollback, channels, governance |
| V1 — assembly visualization | Not Started | 8 leaves. Mesh, seams, arrangement, desktop and browser inspection, 6DoF and validation. Parallel to G-gates. |
| V2 — physically validated simulation | Not Started | 7 leaves. Opt-in XPBD research, cloth handling, calibration, observables and evidence-gated claims. Parallel and uncapped. |
| Product code (`crates/`) | In Progress | Scalar/Design execution,static geometry,garment inputs,Pocket/Closure operation and placement member/copy/source joins pass focused checks. Placement current references,native/cohort,physical and app/storage/release proof remain |
