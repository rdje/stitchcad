# Full-text book search

Search indexes every registered chapter's complete text and returns one result per matching
chapter. The supported heading-split-level=1 setting groups results by chapter;results open
the containing chapter. Use its section navigation for finer anchors. No chapter is excluded and
no legitimate product prose is removed to meet a search-size warning. See the
[mdBook search contract](https://rust-lang.github.io/mdBook/format/configuration/renderers.html#outputhtmlsearch).

Publication checks require exactly one local search document for every SUMMARY chapter,nonempty
stored text and actual full-text body postings for every document. Missing or duplicated chapters,
empty text,lost body postings and invalid result anchors refuse. The guarded publisher admits the
recognized large-index warning up to 16 MiB of index JSON. An unexpected warning stops publication.
D339 adopted chapter grouping after the default section index crossed mdBook's warning threshold;the
same-source migration census retained every chapter's searchable words. Focused in-memory controls
exercise actual data refusals without changing generated or source bytes. This data-only checker
needs no extra runtime or external service;the separate native query check below uses host Node.

Copied publication fixtures include the generated searchindex-*.js alongside the rendered HTML.
Both the complete copy plan and each copy effect check the index as an input/output. Before each
intentional publication fault,the copied book must pass the same checker and match the live
baseline. A missing index therefore cannot masquerade as an intended source-link refusal.
The checker reads the data wrapper without executing JavaScript. Its50 publication controls
retain the original45 checks and add five search-data refusals. Independent controls reject
actual omissions of the index plan and copy. The fixture checks the private renderer and current
availability routes against the reviewed source. It then verifies the earlier search, copy and
mutation behavior. Six injected changes confirm that these checks detect a dropped guard.

## Capture a fresh comparison

The diagnostic capture renders the authored chapters twice, once grouped by section and once by
chapter. It records source hashes, the mdBook version, both logs and document, JSON and script sizes.
The guarded `make book` command renders the expanded workflow tables and glossary A–Z links. D568
tracks using that same expanded source in both diagnostic renderings. Choose a fresh directory
under `target` for each capture.

```bash
python3 -I -B docs/tasks/artifacts/book_publication/search_migration_capture.py --output target/book_search_my_new_capture
python3 -I -B docs/tasks/artifacts/book_publication/search_migration_contract.py --baseline target/book_search_my_new_capture/level3 --candidate target/book_search_my_new_capture/level1 --sources target/book_search_my_new_capture/source-sha256.json
```

The writer validates all original inputs and five metadata/log destinations before reserving
the capture directory exclusively. A competing creator causes refusal before any metadata is
overwritten. Existing captures are immutable inputs;select a fresh name rather than rerunning one.
Nested paths,symlinks,foreign volumes and Git boundaries retain the shared producer guards.
Both renderer children use the guarded local tool,prepare local stores and disable source creation.
The section baseline accepts the recognized large-index warning. A warning in the chapter rendering
stops the capture before writing `measurements.json`. Both logs remain available. On December 5, 2026,
mdBook warned at 10,943,745 bytes for the chapter rendering. D568 tracks aligning that decision with
the guarded publisher's ceiling. A failed child, unexpected warning or changed source also prevents
successful measurements.

The read-only comparison requires the exact current complete source hashes,all registered
chapters and equal stored chapter words and actual indexed terms. It reads data without executing
search JavaScript. It supplies search-coverage evidence,not browser application or release approval.
The focused capture watcher separately checks warning/warning-free section baselines,five writes,five failure
paths,the original/fixed ownership collision,thirteen path/input refusals and ten actual body
faults, including omission of the glossary generator hash. Native renderer evidence comes from actual mdBook builds.

## Upstream field-isolation diagnosis

The0814 D372 diagnosis measured the0813 corpus:a12993569-byte JSON index with118 chapter records.
The body index occupies5318916 bytes and the breadcrumb index5321651 bytes,although stored
breadcrumb text totals10580 bytes. Every body term/document pair also occurs in breadcrumbs.
Run the read-only `python3 -I -B docs/tasks/artifacts/book_publication/search_index_census.py`
through the local producer profile to rederive the actual current sizes and coverage.

The upstream [field-isolation fix](https://github.com/mattico/elasticlunr-rs/commit/b7efca70afbe7bbed0a428f8cfff2abff93270e3)
moves token frequencies inside the field loop and adds independent field/frequency regressions.
[Published3.1.0](https://crates.io/crates/elasticlunr-rs/3.1.0) follows that fix.
0815 built published mdBook0.5.4 locally with that dependency;0817 selects it explicitly for Make,
publication and diagnostic capture. No upstream source is patched. Full text,chapter routes
and unexpected-warning refusals remain required. Search ranking and reader latency are unmeasured.
The old ambient renderer remains a diagnostic baseline;normal builds never select it. The native
query checkpoint below completes D372's declared search checks. No warning is hidden or reclassified.

## Isolated renderer checkpoint

0815 built the published mdBook0.5.4 package in target/cargo-home;Cargo resolved and compiled
elasticlunr-rs3.1.0. No external executable,repository or dependency source was modified.
The native field probe authors a tiny book with distinct title,body and breadcrumb words plus
a repeated title word. The ambient renderer fails with body frequency2 and a body-only word in
breadcrumbs;the local renderer passes with body frequency1 and the word absent from breadcrumbs.
Both binaries report0.5.4,so a version string alone cannot establish corrected indexing.

```bash
python3 -I -B scripts/local_environment.py -- python3 -I -B docs/tasks/artifacts/book_publication/search_field_probe.py --output target/book_search_my_local_field_probe
```

Use a fresh capture path. The probe reserves it before writing all three fixture inputs and
retains the native build log and result,including a failed observation. `--ambient` selects the
read-only host renderer solely for a diagnostic baseline. The normal probe uses the explicit
target/cargo-home/bin/mdbook path;symlink,foreign-volume and nested-repository inputs refuse.

The isolated same-source118-chapter candidate has a7712945-byte payload and no renderer warnings.
Stored document fields,chapter URLs,search/display options and per-chapter stored words/indexed
term sets match the baseline exactly. Breadcrumb postings shrink to36944 bytes;field membership
and frequencies intentionally change to the upstream-corrected values. This is tool-build evidence;
the native query checkpoint below extends it without granting browser UI or latency approval.

## Guarded local setup

```bash
python3 -I -B scripts/book_tool.py install
python3 -I -B scripts/book_tool.py version
```

Setup uses Cargo's published install API with version0.5.4 and the explicit target/cargo-home root.
It resolves compatible dependencies without the older bundled lockfile,then checks the installed
version and runs the native field probe in a fresh target/book_search_install_checks capture.
An existing same-version binary must pass that probe too. If it retains the older dependency,
`python3 -I -B scripts/book_tool.py install --force` rebuilds only the project-local executable.
Every tool/metadata destination is planned before installation;aliased or hard-linked metadata
and unsafe tool paths refuse before Cargo dispatch. Missing tools refuse before version dispatch.
The selector API returns the guarded explicit executable used by Make,publication and capture.
Selector/profile/binary hashes join complete build inputs;missing or unsafe tools refuse before
output preparation. `make book` publishes through the existing private renderer/warning boundary.
Host executables and shared caches receive no writes.

The environment probe suite watches four pre-dispatch path refusals and two exact argument/status
controls in book_tool_contract.py. Its fake children provide path/dispatch evidence;the native
post-install probe supplies field-isolation evidence. These are distinct checks.
All four new search/tool sources are registered in producer_entries.tsv. D376 repaired the
missing rows that made the complete source census refuse;the passing census remains inspection
inventory evidence and grants no runtime/locality signoff. Broader D156 integration is still owned.

## Native query verification

After building the book,run the actual generated search engine and index:

```bash
python3 -I -B scripts/local_environment.py -- python3 -I -B docs/tasks/artifacts/book_publication/search_query_contract.py
```

The14 cases cover deep body API names,case folding,prefix expansion,an accented sewing term,
ordinary introduction prose,a title query and empty/no-match inputs. Every positive query must
include its independently named chapter;every returned URL must land on a real chapter/anchor.
The complete registered-chapter data contract remains required. Four controlled result faults
reject missing queries,hits,foreign URLs and duplicates. All input bytes remain unchanged.
Use --book with a repository-relative chapter-profile snapshot to check that snapshot instead;
section-profile snapshots refuse the one-record-per-chapter contract before JavaScript dispatch.

This diagnostic needs Node22.8+ as a read-only host runtime,a necessary external platform dependency.
It uses core modules only and sends guarded engine/index bytes on stdin;no npm packages,network,
browser profile or generated file is needed. Ambient NODE_* options are removed and the documented
[compile-cache disabling flag](https://nodejs.org/api/cli.html#node_disable_compile_cache1) is set.
VM execution has finite timeouts;the child also has an overall timeout. The standard publication
runner includes this native check after its existing renderer/data controls.

These are engine-query and chapter-landing checks. They establish no browser keyboard/teaser UI,
ranking-quality,reader-latency,geometry or release claim. The upstream field fix deliberately
corrects field membership/frequencies;the old erroneous scores are not a compatibility oracle.
D372's0818 checkpoint combines warning-free local publication,exact full-text/chapter coverage
and14 real engine queries across118 registered chapter landings. It closes that search defect;
the broader G1 application/browser and release gates retain their separate owners.

