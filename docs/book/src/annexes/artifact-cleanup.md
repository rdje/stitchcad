# Annex: guarded artifact cleanup

Cleanup removes regenerable, ignored project outputs using a frozen plan. It preserves tracked
inputs, package stores, current dependency binaries, scaffold backups and audit records. The
[producer profile](../build-and-checks.md#local-producer-profile) keeps stores, scratch and output
on the repository volume; all persisted candidate paths are relative to the current repository.

## Plan, review, then apply

Choose a fresh run name under target/artifact_cleanup_audit. Both modes require exactly the
mode and run directory shown below. A plan freezes the producer hash, Git HEAD, complete tracked
content hash, candidate fingerprints and skipped paths. Each candidate records its relative path,
file/tree kind, file count, byte count and SHA-256 fingerprint.

```bash
python3 -I -B docs/tasks/artifacts/artifact_cleanup/cleanup.py plan target/artifact_cleanup_audit/daily-example
# Inspect plan.json in that run directory before applying it.
python3 -I -B docs/tasks/artifacts/artifact_cleanup/cleanup.py apply target/artifact_cleanup_audit/daily-example
```

The example name is illustrative: use a new name for each actual run. Plan and result JSON files
are created exclusively, with sorted keys, two-space indentation and one terminal newline. An
existing plan is never overwritten. An already applied run refuses. Any change to HEAD, producer,
tracked content, candidates or skipped entries refuses with plan drift; create a fresh plan.

When a selected log supports historical evidence, copy it to a protected `target/history-proof-*`
directory on the same volume and verify the copy byte for byte before applying the plan. Preserve
the original path relative to `target/` beneath that directory so the copy can be found later.

The entry validates its own source, local profile and strict process checker sources before use.
It checks the selected audit directory and plan/result file before metadata delegation, then
validates every Git-listed tracked input before creating stores or audit directories. Apply also
checks plan.json as a read-only input. All Git/process children receive the local environment;
valid prepared stores and unrelated values survive. Read-only tracked inputs may have hard links.

Every audit write has a fresh exact-file plan. Result aliases, hard links, directories or invalid
parents refuse before deletion. Borrowed save(path, value) validates its selected output under
target before its exclusive write. Borrowed apply(directory) validates the same audit authority
as the CLI; its directory must be under target/artifact_cleanup_audit with one run component.

## What can be selected

The census checks doctrine/scratch/tmp, Rust incremental and rendered-book trees, plus ignored
.log, .bin, .tmp, .orig, .rej and .DS_Store strays under target. Protected stores and dependency
binaries are pruned. Retained numerical proof stores target/trig_forward_certificate/ and
target/inverse_threshold_certificate/ and target/irrational_platform_certificate/ are protected,
including .bin payloads,checkpoints,frozen sources,executables and original browser captures.
Legacy native roots root_body_faults,arc_body_faults,forward_body_faults,inverse_body_faults,
tangent_body_faults and tangent_resource_body_faults directly under target are also protected.
Saved project folders under `target/projects/` and managed Chrome storage under
`target/browser_app/managed/` are protected. A project attachment may end in `.bin`, and Chrome
uses `.log` for the IndexedDB transaction log. Both can contain parts of a user's saved project.
The ReasonBraid state under `target/reasonbraid/` also stays outside the cleanup census.
Directories under `target/` with a `project.json` marker receive the same protection. This covers
saved test projects opened outside the usual stores. The census prunes those directories and the
inspector refuses both their files and any cleanup tree that contains a saved project. A malformed
or linked marker also holds the directory for review.

D497 reproduced this with 12 binary attachments in saved browser test projects. The first
plan was withheld. The revised plan excluded all 12 attachments, and an independent census
after cleanup verified their hashes and all 570 selected paths absent. The focused fixture
also verifies that an ordinary scratch log beside a saved project remains eligible for cleanup.
Retained archive/search workspace families are protected below. Generic cleanup cannot retire those records;
any later retirement needs its own task and evidence. Unsafe entries appear in skipped with a reason; they are never followed or
removed. Nested Git markers, symlinks, foreign devices, special files, nonignored paths and tracked
descendants refuse. A regular deletion file must have exactly one hard link. Directory link counts
retain their normal semantics; a linked read-only input is distinct from a deletion candidate.

Fingerprinting reads bounded chunks and includes each path, kind, file size and content digest.
Apply rechecks the complete frozen census, then each candidate immediately before removal. A
current tracked-content digest must still agree afterward. It verifies all selected paths absent
and records removed tree/stray/file/byte totals, zero residue, unchanged tracked inputs and skips.
An error stops the operation; it supplies no rollback for artifacts already removed.

### Retained proof workspace families

D342 exposed nine proposed log deletions inside four original0586 book-search captures. The
independent preservation review refused the frozen plan before any deletion;all nine fingerprints
remained exact. Generic suffix matching had treated retained proof logs as disposable outputs.

The inspector now refuses every root under target whose first child starts with history-capture-,
history-generations-,history-proof-,history-review- or book_search_. The census prunes those
whole families before traversal,including future capture identities. Package stores,numerical
certificates,Git boundaries and all previous guards retain their existing protections. A similarly
named folder nested under an ordinary output root stays eligible for normal review.

The watched fresh fixture checks all three numerical stores and all five future workspace families,
plus two ordinary outputs. Four compiled actual omissions independently expose numeric-store
removal,family predicate removal,direct-inspector guard removal and census-prune removal.
The intact inspector/census refuses the retained roots and never traverses them;all fixture and
source bytes remain exact. These controls never call project cleanup apply. The legacy policy
comparator checks the original bodies and constants through documented exceptions for protected
stores and both family guards. It pins all five family prefixes.
The fixture probe also compares the inspector byte for byte with the reviewed saved-project and
managed-listener protections. Its omission controls check both project-marker guards, the retained
proof guard and the listener store.
Its continuity check verifies retained archive bytes, the order of earlier tasks and the current
resume pointer. For example, the task index can name a pre-push activity while `MEMORY.md` names
its specific publication leaf. That leaf must have a unique canonical owner in the tree.

A new retained proof workspace must use one of these families or receive an explicit protected
root before creation. Every actual cleanup still requires frozen-plan review and preservation
receipts. A rejected plan remains evidence and cannot authorize a later run;fixes require a fresh
plan after their commit. The latest completed cleanup date changes only after actual safe removal
and an immediate independent residue census.

A copied book can still hold a retired source asset. On an unexpected-entry refusal, match the
specific copy to the published source and verify it is an ignored, locally owned output before
removing it. The December 5 repairs removed exact screenshot copies from reused recipe,
inline-context and formula fixture trees. The input, scalar, binding, replay and signed-angle plans
all passed after removal. The formula-input probes passed 130 contracts and three end-to-end cases.

## Process evidence is required

Before deleting anything, apply runs the project-owned scripts/check_handoff.sh. The canonical
checker requires successful, nonempty, structurally complete ps/lsof evidence and caller ancestry.
An unavailable or malformed census refuses2; a live project job blocks1. Both statuses abort
cleanup before removal. A complete clear census permits cleanup. The inherited neutral checker
is retained as provenance and is not used to authorize deletion.

If OS evidence is unavailable, obtain the necessary OS-visible execution access and rerun.
The checker uses strict admission by default. Apply accepts `--idle-cua` when no computer-use
activity is pending. Use `--managed-reasonbraid` to attest a ready managed listener.

```bash
python3 -I -B docs/tasks/artifacts/artifact_cleanup/cleanup.py apply target/artifact_cleanup_audit/daily-example --idle-cua --managed-reasonbraid
```

The managed option requires the live supervisor and its worker to hold files only in their
protected listener directory. An unattested listener or any other project job still blocks removal.

The December 4 run removed three reviewed output trees and 35 strays. The independent census
confirmed all 38 paths were absent, 5,943 skipped paths remained, and 2,095 tracked inputs and
19 preserved logs matched their recorded hashes. The managed listener reported ready after cleanup.

After a real run, inspect selected-path residue without activating the producer launcher, which
would recreate scratch. Overwrite the latest cleanup record in docs/ARTIFACT_CLEANUP.md and
commit its owned task. Rebuild native/WASM/book outputs and run the appropriate controls only
after the immediate residue proof. All roots and examples remain relocatable.

The latest run and its owning task are recorded in docs/ARTIFACT_CLEANUP.md. A preservation
receipt states its actual scope: hashing selected original generation workspaces does not mean
that every protected dependency or numerical-proof store was hashed. Candidate separation proves
those stores were outside the deletion set. Regenerated book/scratch output after the immediate
residue census is expected and does not invalidate that census.

On December 6, the cleanup removed 17.27 GB of generated files, including
948 individually selected logs. The broad plan held incremental build trees
with hard-linked objects. A separate frozen plan verified and removed 8,187
single-link Rust cache files. Both residue checks passed, and the sampled
hard-linked objects and tracked inputs matched their original identities.

The 2026-11-01 run (2026-11-01 14:33 UTC) used a fresh frozen plan and unchanged strict guards. It removed
four reviewed regenerable trees:154 files,20669068 bytes,with no stray-file deletions. The trees
were rendered book output,doctrine scratch,tool scratch and empty temporary output. The retained
scratch reader copy matched tracked part931;doctrine staging snapshots and the tool cache were regenerable.

OS-visible strict idle admission passed before removal. The immediate independent census ran
without activating the launcher:all four selected paths were absent and tracked bytes matched
the frozen source digest. All2243 unsafe/ambiguous skipped paths still existed. Dependency stores,
numerical/legacy-native and retained-proof roots were outside selection;this is a separation
proof,not a whole-store byte-hash claim. Audit plan/review/result/independent-post records are in
protected daily-20261101-native. The prior published run's complete scope remains in retained part937.
Book/scratch regeneration follows that immediate residue proof and does not invalidate its cleanup moment.

The 2026-11-05 run removed four reviewed regenerable trees:rendered book output,doctrine staging
snapshots,a local tool cache and empty temporary output. The frozen result records159 files and
18967760 bytes. Strict OS-visible idle admission passed. Before any producer launcher ran again,
an independent census found every selected path absent,all2254 skipped entries still present and
tracked bytes equal to the frozen digest. Receipts remain under
target/artifact_cleanup_audit/daily-20261105. Protected proof and dependency stores were outside
selection;this is no claim that every store byte was hashed. Later regeneration is expected.

### Incomplete runtime observations

SPINE.23r captured a recurrence: lsof emitted descriptor4 and a name without the requested type.
Sanitized shape/hash evidence and the independent missing-type fixture reproduce the refusal2;
a new actual type-guard fault requires an assertion red. No unreadable handle is exempted.
A fresh full census then passed0. That proves its own snapshot, not the refused one. The earlier
unretained failure remains unexplained; no kernel cause or scheduling race is inferred.

lsof may omit unavailable fields, as its field-output manual explains. On Darwin, Apple's
[process_vnode implementation](https://github.com/apple-oss-distributions/lsof/blob/main/lsof/dialects/darwin/libproc/dfile.c)
prints the `(revoked)` marker after a vnode-information lookup returns ENOENT. Its own comment
warns that this error does not always establish revocation. The marker cannot certify that a
descriptor is harmless. See also the upstream [field-output contract](https://github.com/lsof-org/lsof/blob/master/Lsof.8).

The checker distinguishes missing metadata from malformed framing. For example:

```text
handoff: REFUSED — lsof type unavailable for PID 8048 FD 10 (revoked); handle identity unresolved
```

This remains exit2. PID/FD identify the observation; raw handle names are withheld, apart from
the exact producer marker. Missing process/file fields or duplicate names still report malformed
framing. Caller ancestry and runtime process names do not exempt unresolved metadata.

D217 reproduced this in the Codex daemon, session and code-mode host. Independent read-only
libproc queries also returned ENOENT; one owner was outside caller ancestry. The underlying kernel
cause remains unproved. The installed OS tools and libproc are required read-only host dependencies;
diagnostic outputs stay under the repository's protected audit directory.

Restarting the affected Codex runtime outside the active harness is a recovery experiment, not
a proved root-cause repair. Do not terminate the harness from inside itself. After recovery verify:

```bash
bash scripts/check_handoff.sh --idle-cua
python3 -I -B docs/tasks/artifacts/handoff/contract.py --real
```

The first command needs complete OS-visible evidence and no pending CUA call/result. The second
must observe clear0, a controlled real held-file blocker1, then restored clear0. Only then create
a fresh cleanup plan: HEAD, tracked inputs or candidates may have changed during diagnosis.
Until then cleanup removes nothing and the last successful cadence date stays unchanged.

### D217 investigation and discriminating tests

The tracked diagnostic is docs/tasks/artifacts/handoff/d217_probe.py. Snapshot mode compares
descriptor enumeration, both native vnode metadata queries and lsof without publishing raw paths.
Controls use newly owned files/directories and an unattached terminal; existing descriptors are
never revoked or closed. Calibration deliberately removes each reproducing mechanism and requires
an assertion failure. Pure observation controls and exact committed-record retention run with the
normal handoff probes; native calibration also runs before the real handoff baseline.

| Candidate explanation | Experiment | Observation on 2026-10-25 |
| --- | --- | --- |
| lsof alone invents the failure | Query both native vnode flavors directly | Both return ENOENT for the affected descriptor; neighboring metadata succeeds |
| Ordinary unlink or descriptor close explains it | Hold ordinary files/directories across deletion; compare a closed descriptor | Ordinary metadata stays readable; close returns EBADF |
| Terminal revocation | Revoke only a newly owned unattached terminal | Both native calls return ENOENT; lsof emits the exact untyped marker |
| Removed event-only directory | Remove only a newly owned directory held for notifications | Same native/lsof signature, from a different mechanism |
| Every fresh installed runtime starts broken | Initialize an isolated installed app-server, without a thread or model request | Clean and live-directory controls are readable; deliberately inherited removed-directory descriptor reproduces |

These tests establish mechanisms, not the historical identity or destruction event for the original
descriptor10. Matching signatures cannot choose between those mechanisms. The observed runtime is
Codex0.164.0 on Darwin27.0.0, kernel13432.1.9; that exact kernel source tag was unavailable during
this investigation. Apple's published source explains the API/marker paths, without certifying the
installed kernel's exact failing instruction: [native vnode queries](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/proc_info.c).
The process lists remain stable during the production
capture; no whole-process permission denial was observed. An equal enumeration cannot prove that
an individual descriptor was never reused.

The 2026-10-25 recovery experiment replaced app-server65756 with66024, whose vnode metadata was
readable, but retained updater8048 and its unresolved descriptor. The release-matched
[restart implementation](https://github.com/openai/codex/blob/rust-v0.164.0/codex-rs/app-server-daemon/src/lib.rs)
keeps an enabled updater; restarting the app server alone does not reset its inherited descriptors.
After checking executable, start time, PID record, caller ancestry and children, a single SIGTERM
stopped that separate updater gracefully. Running the installed daemon start command with
close_fds=True replaced it with42768 without replacing active app-server66024. The
[updater termination handler](https://github.com/openai/codex/blob/rust-v0.164.0/codex-rs/app-server-daemon/src/update_loop.rs)
returns on SIGTERM. Both replacement processes supplied readable vnode metadata. The full strict
census and real clear0/held-file1/restored0 passed; cleanup then applied with zero selected residue
and unchanged tracked bytes. Protected startup/recovery-20261025 audit records retain the receipts.

This proved operational recovery at0235. The historical descriptor's identity and invalidation
event remain unproved. The later investigation below establishes and repairs a reproducible
inheritance class; it does not identify the old object. The checker remains strict.
Root owner: cleanup4.hunt in the producer task tree. Never signal a PID from an old receipt without
fresh identity and ancestry checks, and never terminate the active harness from inside itself.

```bash
python3 -I -B docs/tasks/artifacts/handoff/d217_probe.py snapshot --pid 1234
python3 -I -B docs/tasks/artifacts/handoff/d217_probe.py calibrate
python3 -I -B docs/tasks/artifacts/handoff/d217_probe.py runtime --binary /path/to/installed/codex --inherit removed-event-directory
```

The PID and executable path are examples; select the observed process and installed executable.
Runtime mode uses a fresh project-owned state directory and a separate process group. It closes
unselected inherited descriptors, sends only initialization, and verifies its child exits and its
process group disappears. A successful diagnostic is not permission for cleanup deletion.
Isolation follows the documented [Codex state location](https://learn.chatgpt.com/docs/config-file/config-advanced#config-and-state-locations)
and [app-server initialization](https://learn.chatgpt.com/docs/app-server#protocol); no inference is requested.

### Reproduced launch defect and tested local candidate

The 0236 investigation uses the actual installed managed-daemon launcher in private state.
Native device/inode and descriptor flags identify the same controlled directory in both detached
processes before deletion. The close-on-exec flag is unset. Removing the directory then produces
the exact unavailable native/lsof metadata; restarting the app server retains the updater's fault.
Already removed directories and freshly owned revoked terminals also propagate when supplied at
launch. Closing unrelated descriptors or setting their close-on-exec flag prevents this chain.
This establishes a reproducible inheritance defect; the old descriptor10's historical object and
event remain unknown. No lsof or kernel-bug claim is needed to establish this launcher behavior.

The [release-matched detached spawn](https://github.com/openai/codex/blob/rust-v0.164.0/codex-rs/app-server-daemon/src/backend/pid_start.rs)
starts a new session without filtering unrelated inherited descriptors. The tracked patch
docs/tasks/artifacts/handoff/d217_daemon_fix.patch sets their close-on-exec flags in the forked
macOS child, preserving standard streams, the parent's flags and Rust's launch-error channel.
It uses the [documented child execution approach](https://docs.rs/close_fds/0.3.2/close_fds/).
The patch changes two source inputs in revision6aaac694803004a63c6f393d153c96d22521a6b9;
9434 other release files remain exact. The generated dependency lock is retained separately;
existing registry versions/checksums stay fixed, with only the pinned descriptor helper added.

The optimized CLI prevents all three fault cases and preserves both clear controls in the same
five-case installed-daemon experiment. Three compiled regression tests cover inheritance, parent
preservation, standard streams and exec-error reporting. Omitting the actual guard fails its
identity assertion; restoration passes. All88 daemon unit tests pass with the shorter project-local
temporary directory target/t, avoiding the initial fixture socket pathname-limit failures.
Pure observation/patch-selector controls run with the ordinary handoff probes. Native controls
require Darwin and the selected installed or locally built executable; no CI-platform equivalence
is inferred. The new private tools never request a model turn.

```bash
python3 -I -B docs/tasks/artifacts/handoff/d217_daemon.py --binary /path/to/codex
python3 -I -B docs/tasks/artifacts/handoff/d217_daemon.py --binary /path/to/patched/codex --expect-contained
python3 -I -B docs/tasks/artifacts/handoff/d217_upstream.py verify
python3 -I -B docs/tasks/artifacts/handoff/d217_upstream.py calibrate
```

The retained source archive, optimized candidate and build receipts are under
target/artifact_cleanup_audit/d217-upstream-0164; native verdicts are in recovery-20261025.
The complete package preserves its matching companion tools/resources, replaces the CLI and
updates the CLI's voice-resource checksum. Its sidecar records the local patch and file hashes.
Supported native installation and exact original-version rollback pass in a fresh private home;
the tested source selection is a separate local release and never overwrites the vendor release.

**Activation changes the shared Codex daemon and pins production automatic updates.** The
director completed this on2026-10-25 from a standalone Terminal. For a vendor installation,
the script rechecks package hashes, refuses active-harness ancestry and preserves the
native installer's interactive confirmation. All Codex sessions using that daemon are interrupted.

```bash
python3 -I -B docs/tasks/artifacts/handoff/d217_upstream.py activate
```

The installed CLI matches the tested SHA256
3fe68efdbc14e99cbc614b2615514eaddf7520277696d7aee2eeead56dd2cd79.
All41 package file hashes match; daemon94696 and code-mode host97349 run from the local release.
A complete native capture finds51 readable daemon vnodes and zero host vnodes; both metadata
flavors and lsof are clear. The first changing enumeration is retained separately. No updater
PID or update marker remains; the original vendor binary is unchanged. After a separate DiskWatch
scan finishes, the real handoff control passes clear0/held-file1/restored0. D217 closes for this
verified inheritance repair; historical descriptor identity remains unknown. Cleanup is complete.
For exact-version rollback, the original installed CLI's daemon update --from-cli command selects
the original package through the same native installer; that selection also stays pinned. A normal
daemon update command returns to the production update channel. The private rehearsal proves
package switching and byte-exact rollback, without claiming unobserved UI/model/voice sessions.

## Verification scope

Actual captures execute both mode bodies: creation, two exclusive JSON writes, process dispatch
and removal of isolated controlled artifacts. Independent omissions and unsafe physical audit,
input and store fixtures calibrate the plans. Original policy bodies/constants remain exact through
the declared adapters,including three numerical stores,six legacy native roots and retained-proof family guards. The original
fifteen cleanup cases and eleven compiled guard-fault assertions retain their refusal families.

The watched retained-store control uses fresh owned files and the actual read-only census.
Three numerical stores,six legacy native roots and five workspace families refuse selection;ordinary
.log and prepared scratch remain eligible. Five actual compiled guard omissions fail independent assertions,then
the intact producer passes again. File/source hashes remain unchanged; project apply is never
called. Mirrored local stores exist before Git runs, including a same-volume TMPDIR; platform SDK
scratch caches are allowed inside that ordinary tree and startup warnings fail the control.

```bash
python3 -I -B docs/tasks/artifacts/artifact_cleanup/certificate_store_controls.py
```

The existing cleanup entry suite also runs this control and permits exactly three numerical-store
and six legacy-root additions plus explicit family guards. Other old bodies/constants stay constrained.

D210's real legacy checker returned success on unavailable lsof, and its actual apply body reached
a trapped deletion. The canonical checker refuses that evidence; actual blocked/clear process
fixtures test statuses1/0 separately. D211's multiply-linked candidate was admitted by the old
inspector; the new guard refuses and its omission fails an independent assertion. Linked tracked
inputs remain readable. Real project plan runs preserve every tracked byte and perform no deletion;
controlled process fixtures are not a certificate of an unobserved host's current process state.

```bash
python3 -I -B docs/tasks/artifacts/ci_environment/python_cleanup_entry_contract.py
python3 -I -B docs/tasks/artifacts/ci_environment/python_cleanup_entry_contract.py --real
```

## Guarded cleanup fixtures

The fixture entry is docs/tasks/artifacts/artifact_cleanup/cleanup_probes.py. Loading it runs the
original fifteen cases and eleven in-memory guard faults. Run one real fixture consumer at a time:
its original base is target/scratch/artifact_cleanup_probes, and each selected child must be absent.
A successful run leaves that base empty and preserves the inspector and all six source inputs.

The real package store is checked only with all protections intact. Its guard-removal test uses an
empty owned fixture,temporarily added to the actual inspector function's protected prefixes. Every
original prefix remains;the list is restored on success or exception. This isolates the intended
guard from unrelated Git checkouts inside a populated store. No mutant traverses the real store.
The companion retains the original fixture AST baseline and pins the complete inspector to its
reviewed0645 revision. Relative to0315,the approved delta adds the third numerical store,six
legacy native roots and retained-proof family guards. An actual omission of the proof guard fails
the whole-file comparison. A later producer change requires explicit baseline review;this is not
a moving HEAD comparison. D353 repaired the companion's older pin without changing cleanup behavior.

The continuity mode reads historical records through the public logical archive reader. Three
whole records also match their original0224 Git bytes;earlier logical archive contents,window
order and predecessor task order remain exact while later records/nodes may be added. It checks
the current index and resume pointer against a unique owner in the bounded linked task family.
The active task needs a separate status line to resolve as an owner. For
example, the hosted-verification task resolves under the publication history tree.
The original D34 index/tree disagreement remains historical evidence;the broader PLANNING.5
census stays open. Twelve independent corruptions/unavailable reads and four compiled guard
omissions falsify these checks without editing retained data. The default control watches them too.

Before the first helper executes, bounded metadata checks require a local regular profile file,
a safe scripts parent and no Git marker there. The fixture entry derives its root from itself,
then checks its own source, inspector, profile, canonical checker/census and README. It plans all
fifteen possible fixture directories, their nested directories and four possible file names before
activating stores or creating the base. Each case rechecks its selected complete plan before
creation; source-text fault compilation and the valid fixture's second write receive fresh checks.
Prepared local stores and unrelated caller variables survive activation and every Git dispatch.

The symlinks, FIFO and empty .git markers are deliberately unsafe test data inside newly owned
fixtures. Teardown checks the selected base and owned root before each marker removal, then checks
the exact tree before safe recursive removal. It never initializes a repository. A nonempty marker
stops teardown before the containing tree is removed. An unowned or aliased root refuses deletion.
Setup and the first valid-case write run inside protected teardown scopes: callback or write failures
remove owned test data when that data remains safe to remove. An unsafe root or failed marker removal
stops rather than broadening authority; it may leave that controlled fixture for explicit recovery.

Borrowed case(name, setup, operation, reason, mutation=None) retains its argument contract. A name
must select one direct child of the original base; escaping, absolute, nested and .git names refuse
before effects. The constructor covers keep, link, pipe and output.log plus the nested directory.
Callers own any additional callback actions. A normal borrowed case can use the same public inspector:

```python
import runpy
fixtures = runpy.run_path("docs/tasks/artifacts/artifact_cleanup/cleanup_probes.py")
fixtures["case"]("borrowed", lambda p: (p / "output.log").write_text("owned"),
    lambda m, p: m["validate_plan"]({"a": 1}, {"a": 2}), "plan drift")
```

D214 calibrated two original mutants: removing the symlink or ignore guard can expose a linked
read-only source to the newer deletion-link guard. Only those in-memory mutants isolate that later
guard. The real inspector retains it, with D211's separate actual admission/refusal/omission proof.
Linked read-only profile and README inputs pass all fifteen cases/eleven faults; hashes, aliases and
link counts remain unchanged. An isolation omission reproduces the original masked fault.

The watched fixture control executes the actual bodies and captures plans, activations, directory/
file/symlink/FIFO/marker/tree calls and prepared Git dispatch. Seventeen physical CLI refusals preserve
complete mirror snapshots. Independent plan/helper/ownership/restoration/isolation faults calibrate
the checks; a nonempty fake marker refuses before tree deletion. Those Git ignore dispatch fixtures
are modeled separately from real project consumers. Neither control path calls project cleanup apply.

```bash
python3 -I -B docs/tasks/artifacts/ci_environment/python_cleanup_fixture_contract.py
python3 -I -B docs/tasks/artifacts/ci_environment/python_cleanup_fixture_contract.py --real
python3 -I -B docs/tasks/artifacts/ci_environment/python_cleanup_fixture_contract.py --continuity
```


## Original native proof-log recovery

D348 found that generic cleanup still admitted legacy native-fault logs as strays. A read-only
call to the actual inspector admitted the original0632 root baseline,without changing its bytes.
The six legacy roots above now refuse direct inspection and are pruned from the census. New native
replays already use fresh identities under the protected numerical capture store.

The0629 audit retained14 earlier native logs:complete0625 root/0627 arc runs and two initial root
build logs. All97369 bytes match recorded sizes and SHA256 values;all original destinations were
absent. Protection was installed before exclusive restoration. All6600 pre-existing files remain
byte-exact;the final6614-file census is exactly the old files plus14 audited restorations. Archival
copies remain unchanged. The latest cleanup date is unchanged;this restoration preserves evidence
without deleting data or supplying a new numerical verdict.

The protected before/after receipt retains the actual old inspector admission,original file census,
recovery map,control output and frozen policy sources:

```text
target/irrational_platform_certificate/legacy-native-0645-20261030T185139231704Z-85350/restore.json
sha256:f85784ab4597ecaa596b5f47583f04ac8e90cf547da77240f71cf41ab5b15773
```

The earlier70-path absence is the immediate cleanup observation;these14 logs have since been
restored. Their original published locations work again. All other old capture contents remain
intact;generic cleanup cannot select these native namespaces again. Four original protection
omissions plus an actual six-root omission fail independent controls;the intact policy passes.
