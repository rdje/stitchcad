# Build and check the project

New task lines: 400 UTF-8 bytes max.

[Checks](annexes/publication-checks.md#checks).

The director2026-11-04 removes all book size containment:chapters,SUMMARY,aggregate content,
file count,line width and navigation depth have no policy limits. Book edits need no growth
receipt or record-change command. General task ownership and accurate product documentation
remain required. Hooks run read-only working/staged book-integrity checks for complete chapter
indexing,regular local inputs and valid native objects. Publication checks retain links,anchors,
learning routes and current API/status correctness. The focused contract lives in
`docs/tasks/artifacts/live_doc_size/book_integrity_contract.py`.

[Full-text book search](annexes/book-search.md) indexes complete chapters with compact result
grouping and checks every chapter,text posting and result landing during publication.

## ReasonBraid coordination

Reuse the enrolled project role and its private checkout-local CLI state. Keep a mailbox event
subscription open during work. The server marks the role online while that subscription is open.

```bash
export REASONBRAID_CLI_STATE=target/reasonbraid/cli
rb mailbox listener supervise --activity normal
```

Run the supervisor in its own terminal. It keeps the saved role connected and replaces a crashed
worker. Check the connection with `rb mailbox listener status --stream`. Use the inbox commands
to open, handle and acknowledge mail. To stop the supervisor and its worker, use
`rb mailbox listener stop` with the same role and store.

For a session handoff, keep the supervisor running and add `--managed-reasonbraid` to the
[handoff check](governance.md#handoff-evidence-before-clearing-a-session).

On 2026-12-03, the StitchCAD role was enrolled and reading its inbox while absent from the live
directory. A live subscription received a readiness event and a mailbox notification. ANVIL
independently confirmed the role online. The explanation was sent to the coordinator and tenant peers.
The subscription then reconnected under the same role after a planned server reload and delivered
the notice announcing guide version 22. The managed CLI later took over that role. Its stream was
ready before and after the original direct subscription ended.

## macOS RAM trend

The rule is to watch the trend, not to wait for headroom. No percentage stops or defers a job.
Start the job, sample while it runs, and compare successive readings. When usage has crossed 90%
and is still rising, tell the director; otherwise carry on
(`docs/decisions/decision_ram-trend.md`).

```bash
python3 -I -B scripts/macos_memory.py
```

Example reading, abridged, with illustrative values:

```json
{"above_flag_line": false, "metric": "macos-cache-adjusted-estimate", "pressure_level": 1, "used_percent": 57.781}
```

`above_flag_line` turns true at exactly 90%. One reading cannot show a trend, so a true value alone
is not yet a situation: 91, 92, 93 is; 91, 89, 90 is not. `pressure_level` is reported context and never
changes the flag. This read-only tool writes no project data, launches only the host `vm_stat` and
`sysctl` observations, installs nothing, and neither starts nor stops jobs. Exit 0 means a reading was
taken; exit 2 means the evidence was unavailable or malformed. Never terminate another project's work.

The metric is named `macos-cache-adjusted-estimate`. Its physical resident categories are
active + inactive + speculative + wired + compressed; it subtracts purgeable and file-backed
cache. Page size and installed RAM come from the host, with explicit bytes and timestamps.
The calculation follows the [Stats reader](https://github.com/exelban/stats/blob/master/Modules/RAM/readers.swift).
It is an estimate, not an exact simultaneous reproduction of Activity Monitor: the observations
are sampled separately, and another process can allocate between them.

Do not use `top`'s cache-inclusive occupied total as the percentage consumed by application,
wired and compressed memory. Activity Monitor lists reusable cached files separately from
Memory Used; [Apple defines those categories](https://support.apple.com/en-sa/guide/activity-monitor/actmntr1004/10.14/mac/15.0).
Nor is `memory_pressure -Q`'s free percentage the complement of this used-RAM metric. Check the
meaning of a counter before applying a threshold. D380 records the incorrect prior refusal.

`--self-test` checks a frozen raw OS observation against independent cache subtraction, pressure as
context only, the exact 89/90 flag boundary and malformed input. The existing CI-environment probe runner
includes it. A live reading is timestamped evidence, never a hand-maintained current baseline.

## Local producer profile

`scripts/local_environment.py` prepares the four destinations below for the listed Make targets.
Use `scripts/run_make.sh <target>` before Make/platform dispatch. Direct Make recipes prepare
children after host dispatch; doctrine driver/hooks and G0 review also prepare their checks.
Driver/review roots derive from script locations before Git. Root-relative paths survive relocation.
Unset/empty values and ambient absolute paths outside the repository select local defaults.
Overrides may name directories under `target/`, relative to the root or absolute at runtime.
Every existing component must be a directory on the repository volume, without symlinks or Git
boundaries. Parent escapes, Git metadata and source-tree stores refuse before any store is created
or child executes. This profile neither migrates nor deletes a shared cache.

```bash
scripts/run_make.sh toolchain
python3 -I -B scripts/book_tool.py install
scripts/run_make.sh check
TMPDIR=target/alternate-scratch scripts/run_make.sh probes
RUSTUP_TOOLCHAIN=1.99.0 scripts/run_make.sh toolchain
RUSTUP_TOOLCHAIN=1.99.0 CARGO_TARGET_DIR=target/alternate-build scripts/run_make.sh check
python3 -I -B scripts/local_environment.py --inspect
python3 -I -B scripts/local_environment.py -- cargo test -p sc-units
```

The toolchain setup command installs the channel selected by `rust-toolchain.toml`; a named override
selects that channel instead. Setup requests the minimal profile, rustfmt, Clippy and the WASM target
with `--no-self-update`. The existing host launcher is a read-only platform dependency. Implicit
installation is disabled, so a missing local toolchain requires the explicit setup command.
Cargo owns its normal fingerprints; `make wasm` no longer deletes fingerprint directories before
validation. The wrapper executes the supplied argument vector directly and preserves the child's
exit status. `--inspect` prints relative destinations without creating them; `--verify` freshly checks effective
variables and existing directories without creating paths. No marker can bypass verification.

| Variable | Local profile behavior |
| --- | --- |
| RUSTUP_AUTO_INSTALL | Forced to 0; implicit toolchain installation disabled |
| RUSTUP_TOOLCHAIN | A named override is preserved; path overrides refuse |
| MAKE_TMPDIR | Coupled to the verified TMPDIR destination for Make temporary files |

Standing probes cover56 runtime cases/13 helper faults,8 concurrent-directory cases/four
body faults across local/CI helpers, two Make faults, one launcher fault, real exec
arguments/status and18 review-child environments. Make captures use compiler stubs; device
mismatch is simulated without off-volume writes. Actual stable setup/native/WASM checks run with
caller exports absent. D156's direct standalone native/temp producer audit under .h2.b remains
required before closure; CI's separate prepare/verify evidence above remains valid.

[Daily cleanup](annexes/artifact-cleanup.md) freezes ignored outputs, proves idle processes and
preserves tracked data/stores. Check selected paths absent before launcher activation recreates
scratch; then rebuild native/WASM/book and run controls. Concurrent creators must remain local
directories; link/type/volume/Git checks precede descent. Latest record: docs/ARTIFACT_CLEANUP.md.

Read the current Knowledge Map with `knowledge-map/scripts/gen_knowledge_map.sh`. Its complete
repository-relative link destinations are checked against the Git index. A saved copy at
`KNOWLEDGE_MAP.md` is ignored. Hooks and CI run the artifact index check, which refuses forced
additions to ignored output paths. Existing artifact families are frozen while their regeneration
workflows are migrated. Authored inputs and producer commands remain in Git.
Map fixtures plan all ten header/log files before writes and Bash dispatch. Handoff fixtures stay
read-only by default; their explicit live mode plans sources, child stores and the held-file output.

## Destinations

| Variable | Repository-relative default |
| --- | --- |
| CARGO_HOME | target/cargo-home |
| RUSTUP_HOME | target/cargo-home/rustup-ci |
| CARGO_TARGET_DIR | target |
| TMPDIR | target/scratch |

## Commands

Use scripts/run_make.sh;Python/Rustup are read-only host tools.
[mdBook setup](annexes/book-search.md#guarded-local-setup).

| Target | Behavior |
| --- | --- |
| `check` | Formatting check, strict Clippy and all native tests |
| `fmt` | Format all Rust sources |
| `clippy` | All targets/features; warnings are errors |
| `test` | All native workspace tests, including documentation tests |
| `wasm` | Build sc-units, sc-core and sc-measure for wasm32-unknown-unknown |
| `book` | Guarded local mdBook build; warnings refuse; output docs/book/book/ |
| `probes` | Run every diagnostic probe suite; name every failing suite |
| `gate` | Run the doctrine registry, including project checks |
| `toolchain` | Install the selected channel/components locally without self-update |
| `hooks` | Activate this repository's Git hooks |
| `bootstrap` | Run the repository bootstrap |
| `update-scaffold` | Run the scaffold updater with the supplied URL |
| `push-due` | Report whether 400 unpushed commits are reached |
| `help` | Print the target list |

For a focused CLI change, the formatting and library lint commands use
the workspace's pinned tools and local stores.

```bash
python3 -I -B scripts/local_environment.py -- cargo fmt -p sc-cli -- --check
python3 -I -B scripts/local_environment.py -- \
  cargo clippy --locked --offline -j1 -p sc-cli --lib -- -D warnings
```

The full check includes library test targets that focused library lint omits;both treat warnings
as errors. Scope a focused result to the actual target it checked. Root and rational fixture readers retain
explicit checks for eight and six cells before named field destructuring;strict test-target lint covers both.

Pushes follow the director2026-10-04 ruling:400 unpushed commits, with an earlier push only
by explicit request. CI/doctrine/hook changes have no automatic exception. The read-only
checker exits0 below cadence,1 when due,2 if Git metadata/count cannot be verified. It never pushes;
Make prints the verdict while deliberately ignoring that diagnostic exit status. Use
`PUSH_DUE_BASE=<revision>` for a historical comparison or a branch without upstream tracking.
For example, `PUSH_DUE_BASE=origin/main bash scripts/check_push_due.sh` compares the current branch
with the local remote-tracking ref. Run full checks, gate and probes before a push. Verify the
live destination and confirm it is an ancestor of the audited commit. When the candidate is on
another local branch, `git push origin HEAD:refs/heads/main` publishes it as a normal fast-forward.
Then inspect the exact commit's CI jobs and steps for the hosted verdict.
Cadence controls run in the environment probe suite, with 19 verdicts and four checker-body
faults. Controlled comparisons use a fixture upstream so isolated branches can run the suite.
Two integrations use real Git counts, including a historical comparison of formerly exceptional paths.

`make probes` ends by naming every failing suite by path. Read that line, not a count of failure
marks in the log: a suite running under `set -e` can stop at its first failing step and print no
mark, while everything after that step silently never runs. For example:

```text
make probes: FAILED: docs/tasks/artifacts/formula_structure/run_formula_structure_probes.sh
```

Copied-book fixtures under `target/` keep their last copy and refuse any entry the current book
lacks, reporting `unexpected copied-book fixture entry`. After a chapter is removed or renamed, the
next full run refuses until that stale copied file is moved out of the fixture. The refusal is
deliberate: a fixture never deletes a file it cannot account for.

A refusal exits2 without executing a child; a running child retains its exit status.
For example, CARGO_HOME=crates/cache refuses as a source-tree store, while an ambient external
Cargo home selects target/cargo-home. TMPDIR=target/../scratch refuses before creating stores.
A named toolchain must already be installed through the explicit setup command; implicit downloads
stay disabled. Existing shared caches are retained, and no project workflow depends on their contents.

## Observed runner scope

At exact pushed8f87a10, the [doctrine job](https://github.com/rdje/stitchcad/actions/runs/37185684578/job/111386981964)
completed all eight steps successfully, including the new driver/profile. The [Rust job](https://github.com/rdje/stitchcad/actions/runs/37185684564/job/111386981852)
completed all eleven: actual stable1.99.0,703 native tests/59 groups, three WASM libraries and four
prepared/verified checkout-volume stores. Rust CI uses its separate explicit CI helper; local
profile/default/fault evidence above remains separately scoped. G1-SLICE.5b.4c.h2.v records the
observation; standalone producer audit .h2.b is still required. Product approval is unclaimed.

## Standalone audit boundary

The maintained producer inventory includes Python scripts, shell bodies and their embedded Python,
Make, workflows, Git hooks, public crate manifests and book configuration. Its tracked entry ledger
assigns each path to the Python, shell/destination or final integration audit. It retains every Python
call and complete non-Python source for inspection, including dynamic delegation and fixture code.
An inventory match establishes coverage of these sources; it does not establish runtime locality.
The census refuses missing or duplicate entries, malformed Python and literal heredoc boundaries,
source symlinks and nested Git boundaries. Its existing diagnostic suite watches those refusals.
Python file/effect ledgers and bounded audit groups accompany source roles. The seam context's
nested build.rs is an ordinary Rust module,inventoried conservatively;it has no Cargo build entry.

The source census covers the application and conformance directories. It includes
the desktop workflow and manifests, both launchers, the quote markup reader, and
the reference skirt PDF recipe. The Python ledgers record which entries launch
tools and which read source. `python3 -I -B docs/tasks/artifacts/ci_environment/producer_census.py`
checks that every source in the inventory has a registered entry.

A pre-repair capture of the actual size-membership mutation body stops at its first directory write
with all five store exports absent, before any source mutation or compiler invocation. This confirms
the original standalone gap owned by D156 .h2.b.p. Use the guarded Make launcher for current workflows while
the remaining direct entries and output destinations are repaired and verified. D156 stays open.

## Direct Python producers

Size-membership prepares the profile before outputs/children, validating sources/directories
before store creation or environment changes. Outputs stay under target/; sources are local regular
files. Parent escapes, symlinks, Git boundaries, foreign volumes, invalid types/control bytes refuse
with local-environment exit2 before children. Named toolchains/unrelated variables remain;
paths derive from the current root.

[Publication checks](annexes/publication-checks.md) guard renderer inputs, private output, public
replacement and fixture lifecycles. Pure APIs and caller stores remain exact; D156 stays open.

Size membership additionally declares all seven numbered mutation logs and restored.log before
reading inputs. Its implementation is an explicit mutable source; its current contract test is a
guarded read-only source. Panic evidence must identify an assertion macro's current source, line
and byte column in the failed-test body. Passed assertion names and labelled expect messages cannot
supply that evidence. Complete intercepted captures check eight children/eight files; four physical
copied-entry controls refuse the first/last log alias, a mutable-source hard link and a missing test
source before any input read, write, activation or child. Native proof remains separate: all seven
real faults match current macro sites, source bytes restore exactly, and the public current Cargo
artifact executes all12 tests successfully.

Size-chart observations now use the same complete plan: eight numbered logs/restored.log, the
mutable implementation and read-only current test input. Complete captures check all nine
children/files; four copied-entry alias/missing-input refusals and eight actual body faults pass.
Separate native replay verifies all eight current macro failures, exact inputs and the public
restored artifact's sixteen tests.

Measurement tables also declare nine logs/two inputs/one mutable source before reads. The existing
source-dependent mutation span is derived afterward. Complete nine-child/file captures and four
physical refusals pass; eight real current macro failures restore exact inputs and the public
sixteen-test artifact.

MTM declares thirteen logs/two inputs/one mutable source before reads. Complete thirteen-child/file
captures and four physical refusals pass; twelve real current macro failures restore exact inputs
and the public fifteen-test artifact.

Collections declare fifteen logs/two inputs/one mutable source, preserving all fourteen cases and
ordered replacement anchors. Complete fifteen-child/file captures and four physical refusals pass;
independent second-anchor omission and inline UTF-8 byte-column controls catch actual body faults.
Fourteen real current macro failures restore exact inputs and the public eighteen-test artifact.

Individual Ease declares eight logs/two inputs/one mutable source before reads. Its six pure
cases and five source-dependent statements still yield the original seven faults. Complete
eight-child/file capture and four physical refusals pass; seven real current macro failures
restore exact inputs and the public thirteen-test artifact.

Ease sets declare eleven logs/two inputs/one mutable source before reads, preserving eight pure
cases and six dependent statements. Complete dispatch/four physical refusals and independent
inline UTF-8 byte-location controls pass. Ten real current macro failures restore exact inputs
and the public fourteen-test artifact.

Signed rounding declares six logs/three inputs/one mutable source. Its imported Fraction fixture
is guarded with the current test; full dispatch/five physical refusals and actual fixture/totality
site omissions pass. The test's totality helper now uses an explicit assertion. Five real current
macro failures preserve all original cases and restore the public four-test artifact.

Unsigned rounding declares twelve logs/three inputs/one mutable source. Independent complete
captures preserve the nine debug calls, additional release call before source restoration and both
restored builds. File/profile/helper/fixture omissions and five physical refusals discriminate.
Nine real debug macro failures and one release failure preserve the original CALL-derived cases;
ten selected inputs restore exactly and both public five-test artifacts pass. Its totality helper
also uses an explicit assertion; production arithmetic remains unchanged.

Length operators declare seven logs/two inputs/one mutable source before reads. Six original cases
select two crossing contracts; complete dispatch/four physical refusals discriminate missing guards.
Six real failures reach current assertion macros and restore nine frozen inputs/three Rust files
exactly. The current public executable passes all four contracts, including the independent pair
oracle and Result typing. No Rust code or tests changed.

Domain diagnostics declare sixteen logs/six unique inputs/five mutable sources before reads. The
read-only public unit test and both private core test modules supply current macro sites; the core
modules also belong to the mutable production set. Complete fourteen-fault/two-restoration dispatch,
eight physical refusals and per-source/site/consumer omission controls pass. Fourteen real failures
match their expected failed-test sets; seventeen inputs restore exactly and current Cargo-selected
executables pass all five public unit tests and all three focused private guards. Rust is unchanged;
the private guards certify totality, separately from geometry.

The lexer entry plans ten diagnostic logs and four inputs under the
[local producer profile](#direct-python-producers) before reading or writing.
Both production files are explicitly mutable. The current public test and its compile-time imported
worked examples are read-only inputs. Failed-body panics must name an assertion macro in that current
test, including the scan helper; a passed test name or assertion-labelled extraction panic supplies
no evidence. Independent complete captures check all ten children, exact source binding and eleven
restoration writes. Six physical refusals and actual guard/helper omissions watch the plans; these
captures certify dispatch separately from native behavior. Nine real mutations preserve the original
cases, twelve frozen inputs and five Rust files. After exact restoration, the current Cargo-selected
executable passes all thirteen public lexer contracts. No grammar or Rust change is needed.

Semantic metadata plans three inputs: implementation, current public test and its compile-time
canonical table page. Ordinary mode declares eleven logs/one mutable source; classifier-only mode
declares neither files nor mutable sources and invokes no native child. It still prepares the local
stores/output directory and checks ten original anchors/current macro locations. Complete captures
of both modes, eight physical refusals and actual source/mode/restoration omission controls pass.
A copied classifier-only run accepts a read-only source with three hard links and ignores unused
log aliases, with no source/output writes. Ten real ordinary faults match their authored failed-test
sets; thirteen frozen inputs/six Rust files restore exactly and the current Cargo-selected executable
passes all five public metadata contracts. No Rust or metadata API change is needed.

Recipe mutations plan seven inputs: both implementations, current public test, three imported
TSVs and the worked-example book page. Ordinary mode declares sixteen logs; coupled mode declares
six, with both production sources explicitly mutable. Classifier-only mode declares zero files or
mutable sources and invokes no native child. Three complete captures preserve the original15+5
faults, exact source binding/child selection/restoration and prepared stores. Twenty-five physical
refusals and actual input/file/mutable/mode/environment/restoration omissions calibrate these plans.
Twenty real faults reach current assertion macros, including small-stack workers; twenty-two frozen
inputs/twelve Rust files/four compile-time inputs and the current full eleven-test artifact restore
exactly. Custom macro messages pass; a labelled join panic alone supplies no assertion evidence.

Statement mutations plan five inputs: implementation, current public test, its two imported TSVs
and the worked-example book page. Ordinary mode declares sixteen logs and one mutable source;
classifier-only mode declares zero files or mutable sources and invokes no native child. Both
complete captures preserve the original fifteen cases, full ten-test selection, read order, child
stores and restoration. Twelve physical refusals and actual input/file/mutable/mode/environment/
restoration omissions calibrate those plans. A copied classifier-only entry accepts read-only
linked input and ignores unused log aliases without source/output writes. Fifteen real faults
reach current macros in every failed-test body, including anonymous worker assertions. Twenty-one
frozen inputs/twelve unchanged Rust files/three compile-time fixtures remain exact; the current
Cargo-selected executable passes all ten public statement contracts after restoration.

Literal conversion plans four inputs: implementation/current public test/two compile-time TSVs.
Ordinary mode declares fourteen diagnostic files/one mutable source; classifier-only mode declares
zero files/mutable sources/native effects. Two complete captures, ten physical refusals and actual
input/file/mutable/mode/stores/restoration omissions preserve thirteen cases, selected exact tests
and the full six-test restoration. Thread panic locations must match current assertion macros; a
nonthread location mention refuses, with an independent legacy-regex body fault. Copied readonly
classifier mode accepts linked input/unused aliases without source/output writes. Thirteen real
faults reach current macros; twenty-two frozen inputs/thirteen unchanged Rust files/two compile-time
fixtures remain exact and the current full six-test executable passes after restoration.

Normalized expression plans five inputs: implementation/current public test/two imported TSVs/
worked examples. Ordinary mode declares eighteen diagnostic files/one mutable source; classifier-only
declares zero files/mutable sources/native effects. Two complete captures, twelve physical refusals
and eighteen mode omissions preserve seventeen cases, exact selected tests and full eight-test
restoration. Current thread macro locations qualify; nonthread mentions refuse, calibrated by an
independent legacy-regex fault. Copied readonly classifier mode accepts linked input/unused aliases
without source/output writes. Seventeen real faults reach current macros; twenty-three frozen inputs/
thirteen unchanged Rust files/three compile-time inputs and the current full eight-test executable
restore exactly. The four repaired D178 classifiers are summarized below.

Normalized recipe plans seven inputs: three implementations/current public test/three imported
TSVs. Ordinary mode declares eighteen diagnostic files/three mutable sources; classifier-only
declares zero files/mutable sources/native effects. Two complete captures, sixteen physical refusals
and twenty-four mode omissions preserve seventeen full-target faults and every source binding.
Current thread macro locations qualify; nonthread mentions refuse, calibrated by an independent
legacy-regex fault. Copied readonly classifier mode accepts linked input/unused aliases without
source/output writes. Seventeen real faults reach current macros in every failed body, including
the small-stack worker; independently authored failed-test sets stay exact. Twenty-seven frozen
inputs/seventeen unchanged Rust files/three compile-time TSVs and the current full eight-test
executable restore exactly.

Canonical recipe plans eight inputs: implementation/current test/four imported TSVs/book grammar/
byte decision. Ordinary mode declares twenty-two diagnostic files/one mutable source; classifier-only
declares zero files/mutable sources/native effects. Two complete captures/eighteen physical refusals
and twenty-four mode omissions preserve twenty-one original cases/full ten-test arguments/restoration.
Current thread macro locations qualify; nonthread mentions refuse with an independent legacy-regex
fault. Copied readonly mode accepts linked input/unused aliases without source/output writes. All21
real faults reach current macros in every failed body, including small-stack workers; independently
authored failed-test sets stay exact. Thirty-one frozen inputs/eighteen unchanged Rust files/six
compile-time inputs and the current full ten-test executable restore exactly. D178 closes after all
four original classifiers and their native cases are independently repaired and replayed; remaining
native groups inspect the boundary before signoff, with no broader affected-population claim.

Checked recipe plans two inputs/21 baseline-fault-restored files/one mutable; class-only zero
effects. Original19 cases/count2 sites/full7 restoration remain exact. Shared546 reds/35
classifiers/36 captures/204 refusals pass. Every real failed body has current macro evidence;
two public acceptance guards/full703 close D184 and the four-family D179. See the
[whole-proof verification](annexes/formula-checked-recipes.md#verification-and-remaining-authority).

Complete checked statement/expression plan, macro/dispatch/fault and restoration receipts remain in
`docs/history/stitchcad-devnotes-part485.md`. Current source/output declarations, alias refusals,
count-limited changes and restored-artifact requirements follow the shared producer profile below;
these retained campaigns certify their captured scope, not later product execution.

Canonical expression plans seven inputs: implementation/current test/three imported TSVs/literal
annex/worked examples. Ordinary mode declares twenty diagnostic files; coupled mode declares four;
both declare one mutable source. Classifier-only declares zero files/mutable sources/native effects.
Three complete captures/twenty-five physical refusals and thirty-five mode faults preserve original
nineteen ordinary/three coupled cases, all five spacing replacements and the coupled_ selector.
Current thread macros qualify; nonthread mentions refuse with an independent legacy-regex fault.
Copied readonly mode accepts linked input/unused aliases without source/output writes. Original19
and3 real faults match authored failed-test sets; every failed body has current macros, including
small-stack workers. Consume each restored full9 executable before the next mode; ordinary evidence
is copied before coupled mode reuses diagnostic filenames. Twenty-six frozen inputs/fourteen unchanged
Rust files/five compile-time inputs remain exact through both runs. A final availability correction
changes only imported annex prose, retaining its six normative rows and the other twenty-five inputs;
the final current full nine-test executable is rebuilt and verified against that exact documentation.
D179 canonical/expression/statement/recipe repaired and independently replayed; no broader claim.
D180 active decision/annex availability drift is fixed; identity bytes/grammar remain unchanged.

D177's fifteen entries/sixteen predicates are now repaired and independently replayed. Current
macro locations and calibrated failed-body controls replace message substrings and labelled
extraction/join panics. This closes that diagnostic defect; the remaining D156 producer plans
continue under their owned native/fixture/delegation/shell groups.

The shared Python API separates inspection from activation:

| API item | Contract |
| --- | --- |
| `plan_producer` | Validate stores/paths; return relative output-directory names; no effects |
| `prepare_producer` | Recheck the plan, create stores/directories and return the activated environment |
| `enter_producer` | Prepare, or print a standalone refusal and exit2 |
| `sources` | Declared input files |
| `output_files` | Declared individual write destinations |
| `mutable_sources` | Writable subset of sources; each file needs link count 1 |

For example, from the repository root:

```python
from pathlib import Path
import runpy

profile = runpy.run_path('scripts/local_environment.py')
outputs = profile['plan_producer'](
    Path.cwd(), directories=('target/check',),
    output_files=('target/check/report.log',), sources=('Cargo.toml',))
assert outputs == ('target/check',)

# Declare any source that the producer may rewrite, including restoration.
profile['plan_producer'](
    Path.cwd(), sources=('Cargo.toml',), mutable_sources=('Cargo.toml',))
```

Missing output files are allowed. Existing destinations must be regular files on the repository
volume; symlinks, including dangling links, refuse. Their parent components also undergo the
directory, volume and Git-boundary checks. A directory declaration alone does not inspect filenames
inside it: each planned file must be declared before producing effects. The remaining producer
filename audit is a priority task within open D156; source/directory guard evidence does not certify
those undeclared destinations.

Existing output files must have exactly one hard link. Source-writing producers also declare
`mutable_sources`, a subset of `sources`; those files must have exactly one hard link before
activation. A missing declaration in `sources` refuses as `mutable producer source is not declared`.
Physical aliases refuse as `hard-linked producer output` or `hard-linked mutable producer source`.
Both activation helpers forward the declaration. Read-only sources retain their existing validation
and may have hard links; inspection still creates no paths or environment changes. The example above
validates Cargo.toml for a possible rewrite without performing one.

Physical fixture controls use three names for one inode and verify all bytes unchanged after
refusal. Native mutation entries still need to adopt complete filenames and explicit mutable sources
in their owned repair groups. Declared source/directory guards alone do not certify source-writing
ownership or undeclared outputs; D156 remains open.

The individual-Ease and Ease-set mutation entries use the same declared-path and profile guard.
Their native runs with caller overrides absent observe seven and ten real assertion failures,
then restore exact source and rebuild each current artifact. Mutation diagnostics run sequentially.

Measurement-table, garment-observation, chart-collection and MTM mutation entries also use
the declared-path guard before output or child dispatch. Each restores its exact source and
runs its complete focused test target again to rebuild the current artifact before returning.

Rounding, length-operator and domain-context mutation entries prepare the same profile and declared
paths. The mixed domain entry validates six unique inputs and five mutable sources before writing.
Unsigned rounding rebuilds both debug and release profiles after restoration; domain diagnostics rebuild both
unit and core targets. Run native mutation diagnostics exclusively.

Lexer and semantic-metadata mutation entries also guard declared paths before source reads or
output. The lexer validates four inputs, including its test and imported examples, and both mutable sources.
Semantic children inherit the prepared stores,
including valid local overrides; they preserve the selected channel and unrelated environment.
Both ordinary entries rebuild their restored focused targets. Semantic classifier-only mode plans
no files or mutable sources; its complete mode-specific proof is described above.

Recipe mode plans its complete files and seven inputs before reads; ordinary/coupled modes declare
both mutable sources and preserve prepared child stores. Classifier-only mode checks all anchors
and current macro evidence with no files/mutable sources/native child. Statement mode likewise
plans all five inputs and sixteen ordinary logs/one mutable source; classifier-only declares zero
files/mutables/native effects. Native modes rebuild the restored full focused target before returning.

Literal and normalized-expression entries guard implementation/test sources and output before
reads/writes, retain child stores and rebuild their full restored targets. Failed-body panic paths,
lines and columns must match current test assertion sites; custom messages pass and labelled expect
panics refuse. Three refusal preconditions now assert explicitly. Thirty compiled mutation cases
are actual macro-site reds; standing controls calibrate broad/prefix/site faults with independent
fixtures. Classifier-only mode checks anchors/noise without native fault dispatch.

Normalized-recipe and canonical-recipe entries likewise validate implementation/test paths before
reads/writes, preserve prepared child stores and rebuild their full focused target after restoration.
The normalized entry declares all three mutated sources and its read-only test source before output.
Both match failed-body panic locations to current assertion macro sites; custom messages pass and
assertion-labelled expect noise refuses. Their38 compiled faults are actual macro-site reds; six
source files remain exact and full eight/ten-test targets pass after restoration. Classifier-only
mode checks anchors/noise without native dispatch. Standing controls exercise actual site faults.

Canonical-expression and checked-expression entries also guard source/output before reads/writes,
inherit prepared child stores and rebuild complete focused targets after exact source restoration.
Canonical coupled selection remains intact; checked-expression classifier-only mode stays available.
Both require failed-body panic locations at assertion macro sites in their guarded current test
source. Custom assertion messages remain valid; assertion-labelled expect messages refuse.

Checked-statement and whole-recipe entries use the same guard and source-location classifier.
The statement entry plans all three mutated sources and its focused test source before activation.
Both preserve prepared child stores/classifier-only modes and rebuild complete restored targets.

Namespace plans 2 inputs/18 logs/1 mutable source; ordered names plan 3/19/2.
Classifier-only plans no files/mutables and invokes no native child. Original 17/full10 and
18/full8 restore; every failed body reaches a current thread macro. See
[namespace](annexes/formula-declarations.md#checked-initial-namespace) and
[ordered plans](annexes/formula-name-scopes.md#ownership-and-verification); D185–187 repaired.

Declaration/exact-name preserve native/doctest targets: [details](annexes/formula-declarations.md#verification-boundary).
Builtin/operator guard3 inputs each with compile-time grammar;22/15 logs/1 mutable, classifier0.
Original21/14 faults/full5/current macros verified. Read-only3 links/unused aliases and
independent modes are checked:
[builtin](annexes/formula-builtin-signatures.md#verification-and-remaining-proof),
[operator](annexes/formula-operator-signatures.md#verification-boundary).

Wanted plans4 inputs/20 logs/1 mutable, classifier0; original19/joint target order/full5+5
restore. Both current test sources and compile-time grammar are guarded:
[wanted plans and proof](annexes/formula-wanted-signatures.md#verification-and-remaining-proof).

Call lookup plans2 inputs/19 logs/1 mutable, classifier0; original18/full5 restore:
[mode plans and evidence](annexes/formula-call-lookup.md#verification-and-remaining-boundary).

Changelog uniqueness checks changelog archives only; retained task/defect receipts may share
work-unit headings. Role and duplicate controls watch that boundary;
all archive descriptors still receive digest and line-count checks.

Expression retains11 exact faults/full15: [plans and proof](annexes/formula-syntax.md#expression-runner-modes-and-evidence).
Reduction retains4 exact faults/full6: [plans and proof](annexes/formula-literals.md#reduction-runner-modes-and-evidence).
D170's four explicit expression refusal preconditions remain.

Coupled input retains7 original filters/full5/current5 and complete8-input/8-log/4-mutable modes:
[plans and proof](annexes/formula-recipe-inputs.md#coupled-input-runner-modes-and-evidence).
D197 all3 families and D198 stale inventory dependency are verified.

Recipe/statement owner compiler entries guard their source/output plans before reads or writes;
the recipe entry also plans this book's example source. Both preserve prepared Cargo/Rustc stores
and consume public current-artifact metadata. Ten real documentation guards require only the
expected E0451/E0515 codes; every recipe chapter example, 14 today, compiles and executes against that artifact.

The coupled static entry validates20 helper/reference/Rust/fixture/chapter inputs and its output
before helper loading or fixture reads. Both modes preserve shared populations, prepared stores
and public compiler/driver arguments. Driver panics must match a current assertion macro's source,
line and byte column; custom messages pass, assertion-labelled expect noise refuses. Exact Rust
source restoration and the complete restored driver rebuild run even after compiler/link refusal.
Captured compiler output proves dispatch separately from native faults; no numerical or physical
authority is added. Publication controls also reject D175's retired whole-static-graph claim, with
an independent later-section fixture and actual compiled catalog-omission assertion failure.

The first-phase bridge plans its own two source paths, output directory and nine file destinations
before loading the coupled module. That module retains its existing20-input import guard and
activation behavior. The producing call rechecks the complete22-source union and all nine outputs
before building, and every native child retains the prepared stores. Import-time bridge inspection
creates no additional outputs. Separate complete captures exercise both modes, all four child calls
and eight text outputs, early output/file-alias and late delegated-source refusals, and nine actual
bridge guard/environment faults. These captures simulate compiler/driver results to check dispatch.
The real consumer separately passes26,723 shared cases,263 public/reference phase cases and ten
reference faults; exact input bytes and the current public compiled artifact are verified afterward.

Standing shared controls cover31 runtime cases,24 output-file controls,26 physical mutable-path
controls and673 actual body faults, with35 calibrated failed-body classifiers,
including thirty-seven real
entry captures at their first write. The membership native run with caller exports absent observes seven compiled
assertion failures, then restores exact source bytes and rebuilds the current artifact with all
12 membership tests passing. All thirty-seven entry captures also refuse a late missing source before
input reads, output writes or child dispatch. Those thirty-seven captures establish their declared
source/directory guards; remaining file destinations still require the priority audit. Python
fixture/output and delegated entries remain under the
bounded .h2.b.p audit. Its finite output/delegation plan assigns each current Python candidate to a
bounded repair group in docs/tasks/G1-SLICE-producers.md. The watched TSV must cover each current
path/kind and terminal group owner exactly; missing, duplicate, malformed or unowned rows refuse.
Actual guard-omission faults and a split-owner positive check watch this planning boundary.
Each group reviews complete sources, transitive public entries and borrowed fixture/root contracts
before repairs. Pure library calls stay pure; historical captures retain fixed source revisions and
fresh-fixture contracts. This plan establishes ownership; runtime locality remains pending.
The additional `python_file_entries.tsv` covers every maintained Python path, including native,
profile and reference entries. Native file repairs have bounded canonical groups in the producer
task tree; the watcher rejects duplicate group identities, oversized groups, membership/owner drift,
and disagreement with the existing output/delegation owners. Split groups retain the parent record
and move membership to terminal children. Independent data refusals and actual guard-body faults
watch these rules. The first native repair is size membership, followed by the other native groups
and the existing fixture/delegation audits. Each repair must resolve its actual filenames, dynamic
label population and delegated public-call outputs before guarding the complete producing entry.
Assigning a source to an owner does not establish destination resolution or runtime signoff.
The original pre-repair capture is retained in the census record; current
captures check the repaired entry. This scoped repair does not close D156.

A new maintained Python source needs its producer row and, when its kind requires them, an effect row,
file row and native group in the same commit. `python3 -I -B docs/tasks/artifacts/ci_environment/producer_census.py`
refuses an unlisted source with its path, and `producer_census_contract.py` refuses incomplete plans.
Sources added after the original division are owned by `.p.o.a42` (numerical platform controllers),
`.p.o.a43` (book renderer tool and fixtures) and `.p.o.f.n17` (search-query and dependency-plan probes).
These rows record ownership and destinations reviewed from source; they are not runtime locality signoff.

Twenty-six native-child capture cases execute actual entries with custom local stores,
intercepting every source/output write and initial/restoration child calls. The declaration entry
also captures negative-construction and native/doc restoration calls. The captures check actual
arguments, working directory, stores, channel and unrelated environment before dispatch. Reintroducing
the prior per-child store reset earns a body assertion failure, as does discarding coupled selection.
These captures compile no native fault;
the exclusive native mutation runs establish that separate proof.
Two complete compiler-entry captures additionally check every Cargo/Rustc/example call and all
generated fixture/log bytes under custom stores. Authored public metadata and compiler results
simulate dispatch only; native owner runs provide the separate diagnostic and example proof.
Three complete static-entry captures check baseline/mutation modes and an early compiler refusal,
with every write and child intercepted. Actual omission faults refuse a book input, mode selection
or restored compiler dispatch. Simulated driver output proves dispatch; native coupled runs supply
the separate shared-case and actual fault proof.

## Book rules at every commit

The ownership and acceptance checks use one path list for staged source
changes. Browser and desktop code, styles, and shaders require a task-tree
record and fresh evidence. An mdBook-only edit still runs the book checks.

The commit gate runs `scripts/check_book_censuses.sh`. It refuses a commit when a chapter uses a name
in code style that nothing declares, when a formula span breaks the grammar, when a registered chapter
has no topic-index row, or when a chapter links outside the book's source tree. A refusal names the
exact fault:

```text
  x `ExampleName` is used by docs/book/src/annexes/logical-inputs.md but no glossary entry owns it
BOOK-CENSUSES: annexes/semantic-recipes.md has no topic-index.md row
BOOK-CENSUSES: annexes/logical-inputs.md links outside the book source: ../../../decisions/x.md
```

To clear the first refusal, add the name to the chapter's own declaration table, at the end of the
chapter, with what it means:

```text
| Name | Meaning |
| --- | --- |
| `ExampleName` | Placeholder for a name this chapter uses. |
```

Cite a file outside the book by its path in code style, or link it through the repository URL. The
gate cannot tell whether a stated meaning is correct, and it does not render the book, so malformed
HTML and rendered anchors remain checks of the pre-push publication suite. Its six self-test arms run
inside the glossary probes, which also refuse a lost gate registration:

```bash
bash scripts/check_book_censuses.sh --self-test
```

## The license census

ADR-0001 settled that the core is `MIT OR Apache-2.0` and that nothing copyleft ships in it. This reads each
package's own license field from `cargo metadata`, including test dependencies, so the list cannot go stale.

```text
$ bash scripts/check_licenses.sh
autocfg 1.5.1: Apache-2.0 OR MIT
num-bigint 0.4.6: MIT OR Apache-2.0
num-integer 0.1.46: MIT OR Apache-2.0
num-traits 0.2.19: MIT OR Apache-2.0
license census: 11 packages, 4 third-party, 0 refused
solver: builds natively and for wasm32-unknown-unknown, alone, and is in the headless and browser profiles
```

It refuses a package with no license field, a license outside its short permissive list, and a workspace crate not
under the workspace license. A new license stops the census until a person reads it. The field is the crate's own
claim: this does not read LICENSE files. The Z3 oracle does not appear because nothing links it.

## Commits stay on the roadmap

Every commit names the roadmap clause it advances. The director asked for this on 2026-11-06, after about
650 commits took the next open task instead of the next clause. Each clause has an id in
[the distance table](availability.md). The message carries one of these lines:

```text
Clause: G1-02                 the clause this commit advances
Clause: G2-01                 a clause of a later gate, which also needs:
Depends: G1-02                the open earlier clause that needs this work
Clause: none                  no clause at all, which also needs one of:
Repair: D392                  a logged defect this repairs
Director: 2026-11-06          a recorded ruling this carries out
```

When Rust source under a crate's `src` directory changes and the book does not, the message must also say
why, as `Book: none — a private rename`. A refusal names what is wrong:

```text
ROADMAP-LOCK: clause: no `Clause:` line. Name the row this advances, or `Clause: none` with `Repair: Dnnn` or `Director: <date>`
ROADMAP-LOCK: clause: G2-01 belongs to G2 while G1 is the earliest open gate; a `Depends:` line must name the open earlier clause that needs it
ROADMAP-LOCK: leaf: G1-SLICE.5f.2.check is `blocked`; the director's hold or its named blocker has to lift first
ROADMAP-LOCK: book: clause G1-05 must state `met` in docs/book/src/availability.md
ROADMAP-LOCK: flip: G1-05 only looks at files: test -f crates/sc-store/src/lib.rs
ROADMAP-LOCK: stop: 50 commits since the last met clause or report. Record what stands in the way in docs/book/src/distance-reports.md, which the director reads, then continue
```

A clause counts as met only when its row's check runs and passes in the commit that claims it, and
a check that only looks for a file or a word is refused. If 50 commits pass with no rise, the next one
stops until [a report](distance-reports.md) says why. New leaves in a gate's tree may go no deeper than an
owner and three levels below it.

Hosted CI replays all of this over every commit since the lock landed, so skipping the local hook does not
skip the rule. To see each rule fire:

```bash
bash scripts/check_roadmap_lock.sh --self-test
```

The lock cannot tell whether a commit really advances the clause it names. That stays the author's
judgment, which is why the gauge counts clauses met rather than commits.

The publication probe checks that the introduction reaches the availability page and that the
availability page links the command references and feature matrix. The roadmap checker compares the
availability counts with the clause tables.

The roadmap coverage census reads the tree ID and roadmap lane as distinct metadata fields. The
G5 tree uses those fields, so its work counts in the ownership census.

The book builder plans its private source copy before creating it. It checks write authority for
the copied chapter before inserting the workflow tables. The builder fixture checks both Cargo
example invocations and the renderer's private input path.

The builder also derives the glossary's A–Z links from its part tables in the private source copy.
Git tracks the definitions and the insertion markers. The staged artifact check refuses a carried
glossary index or generated native and adapter tables in the workflow chapter.
Before a push, the history audit also checks outgoing objects for earlier copies of those outputs.
For example, an authored paragraph edit can create a new chapter object that still carries a
generated table. Publication regenerates the table from the workflow example.

## Formula documentation currency

The publication probes watch current scope in nine formula annexes against public expression,
ordered-statement and whole-recipe check methods. Known retired availability claims refuse;
each introduction links the complete kind-proof boundary. Copied-body omissions must fail the
same stale-fixture assertion as the intact checker. A changed link label remains valid.
The statement contract count is checked against its public test markers, with both declaration
and source-marker faults watched. Actual native tests retain the execution proof.
These finite controls complement chapter/API/link checks; they do not certify all book prose.
Static proofs still grant no numerical execution, physical correctness or product approval.

The exact seam oracle gate is discovered by make probes and invoked directly by the doctrines CI
job. Ten independent producers must match twelve frozen fixtures;missing or unreviewed producers,
failed children and mismatches refuse. Nine finite gate controls also check CI/Make wiring and
original pipeline exit status. Scratch stays under target/seam_oracle_watch on the repository
volume. This local gate proof grants no unobserved hosted CI verdict;that verdict follows a push.

## Names used in this chapter

Every API name and example name this chapter uses in code style, with its meaning. API meanings come from the code's own documentation; example names are not defaults.

| Name | Meaning |
| --- | --- |
| `blocked` | A task-tree leaf status: it cannot proceed until its named blocker or a hold lifts. |
| `met` | An exit clause whose check runs a real product path and passes. |
| `ExampleName` | Placeholder name used by the refusal example in this chapter. |
| `above_flag_line` | `macos_memory.py` output field: true when the reading is at or above the 90% line. It stops nothing. |
| `pressure_level` | `macos_memory.py` output field: the kernel's memory-pressure reading, reported as context only. |
| `sysctl` | macOS command that reads the physical RAM size and memory-pressure level. |
| `top` | macOS process viewer; its cache-inclusive occupied total is not the used-RAM percentage. |
| `vm_stat` | macOS command that reports the page counters `macos_memory.py` reads. |
