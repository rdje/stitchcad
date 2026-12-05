# Command line

The `stitchcad` program runs a recorded session against a project directory: evaluate a recipe, edit a measurement,
undo and redo, solve a constraint, save and reopen. Every edit goes through the command bus, the same path every
other front end will use. The same session always prints the same bytes and saves the same files. It is the
`sc-cli` crate, the `native-headless` front end of roadmap §7.3.

**What works today.** A session supplies named lengths and a scalar recipe. The program builds a real Design from
them, runs the steps below, and prints a transcript. It drafts a real garment: `conformance/reference-skirt/session.json`
is the whole [reference skirt](reference-skirt.md), and it exports the same canonical form, DXF and PDF on every run.
[The dev shell](dev-shell.md) drives session steps from a page.
[The API and MCP tools](api-and-mcp.md) use the same session commands.

```text
$ stitchcad replay session.json project-directory
$ stitchcad profile project-directory
$ stitchcad verify-profile-share received.json "$preview_sha256"
```

## Guided Factory Profile interview

Run `stitchcad profile project-directory` with a saved StitchCAD project. For a first
edition, enter a short name such as `cutting-room` and an edition such as `1.0.0`.
Give the receiving software's maker, name and version. For example, `13.2` names
an exact version and `13.x` covers the version family.

The interview asks what drawing units and DXF version the factory expects, which
line belongs on the cut layer, and who adds seam allowance. Pick a numbered
answer or **I don’t know yet**. Review the answers and select **Save the profile**.
A blank answer or **Cancel** ends the interview without saving an edition.
The [API setup tool](factory-profiles.md#guided-setup-questions) offers the
same questions and typed choices.

For example, if the factory expects millimetres and Release 12, wants the cut
boundary on the cut layer, and needs the outline with allowance, choose the first
answer to each of the four questions. The interview writes its private edition at
`profiles/cutting-room/1.0.0.json` through the same stage and save commands that
the API uses. A later edition with changed answers needs a higher version.

An open answer remains open and retains the instruction to ask a person. The
profile can record a receiver's centimetre or newer DXF requirement. The available
named writer produces the millimetre Release 12 draft described in [DXF output](dxf-output.md).

## A session

| Field | What it holds |
| --- | --- |
| `format` | The session format, 1 |
| `design` | The Design's identity, as a ULID. Every other identity comes from it and a counter |
| `inputs` | The named lengths: `token`, and `um` in whole micrometres |
| `recipe` | The construction recipe, in [the formula language](formula-language.md) |
| `steps` | What to do, in order. The first failure stops the session |

| Step | What it does |
| --- | --- |
| `evaluate` | Runs the recipe against the current Design and lists every binding |
| `closures` | What closing each [closure](closures.md) of the drawing does |
| `walk` | [Walks each seam](walking-and-truing.md), naming what explains any difference |
| `plant_balance_notch` | Plants a notch on both sides of a seam, as one edit |
| `true_seam` | Makes a seam's sides match within a stated limit, as one edit |
| `edit_edge` | [Edits a named edge](stable-references.md), as one edit |
| `references` | Lists what holds an edge, where it lands now, and any repair tasks |
| `repair_reference` | Says where an orphaned reference goes, as one edit |
| `regenerate` | [Draws every size](grading.md) the draft names, changing nothing in the design |
| `grade` | [Moves the sample by a table of rules](grading.md) and rebuilds each size, changing nothing in the design |
| `check_extremes` | [Checks the smallest and largest sizes](grading.md) after they have come through a file |
| `export_graded` | [Writes one grading mode](grading.md), with what it loses in its record |
| `preview_quote_pack` | [Reads the quote pack inventory](#preview-the-quote-pack-inventory) for the current drawing |
| `export_quote_pack` | [Stages the checked quote](#save-a-checked-quote-pack) for the next save |
| `preview` | What one input's new value would change, computed on a copy: `token` and `um`. The Design, its revision and its history stay as they are |
| `change` | Replaces one input's value through the bus, at a new revision. `token`, `um`, and optionally `expect_revision` |
| `undo` | Returns the Design to its state before the last change, under a fresh authority check |
| `redo` | Reapplies the last change undone |
| `solve` | Checks one constraint: the input named by `token` may be at most `at_most_um`, using [the constraint kernel](constraints.md) |
| `render` | Draws an outline as SVG. `outline` lists points, each naming two lengths: a binding, an input, or `zero` |
| `export` | Adds the last drawing to the project at `path`, and reports its digest. The next `save` writes it |
| `stage_profile` | Validates and stages a complete Factory Profile, returns its project path, and leaves the design revision as it was |
| `stage_profile_observation` | Takes one observation and appends it to the private ledger pending `save`. Returns the ledger path and preserves the design revision |
| `stage_profile_withdrawal` | Takes one `revocation` of an active observation. Returns the ledger path and appends the withdrawal pending `save`, preserving the design revision |
| `preview_profile_share` | Shows the exact public payload for a saved Factory Profile edition and its digest |
| `prepare_profile_share` | Stages a local review packet for a confirmed public preview digest |
| `save` | Saves the project as one [crash-consistent commit](project-store.md), keeping files and fields it did not write |
| `reopen` | Rebuilds the Design from the saved project, checking that its identity matches the session |
| `draft` | Draws the pattern pieces from the evaluated lengths. Explicit pieces install or update the draft description. With no `pieces`, it redraws the current description |
| `inspect_draft_pieces` | Reads authored pieces and the current `published_model` |
| `export_pattern` | Adds the drafted pattern to the project and reports its digest. It supports canonical, DXF, PDF and pinned Factory Profile exports. The next `save` writes the files |

## Inspect a saved draft

After reopening a saved project, add `{"do":"inspect_draft_pieces"}` to
read its authored inventory at the current revision. For example, the
reference skirt has five pieces. The `skirt_back_left` row has quantity
1 and names `skirt_back_right` as its mirror source. The report carries
the draft's style, size, any piece cutting instructions and the authored
material declarations. A missing declaration appears as null. The step
needs inspection authority and writes no project files.

For a fully bound panel, `published_model` reports the validated panel
ID and its physical copies. It joins each copy name to the copy's saved
identity. A draft with a missing copy list keeps its authored rows and
reports an open published model with an empty copy list.

| Published model field | Meaning |
| --- | --- |
| `state` | `known` for the published structural inventory or `unknown` when it is open |
| `piece_ids` | Structural Piece identities in authored order |
| `copies` | Named physical copies, with their IDs, owning Piece IDs and orientations |
| `material_ids` | Material catalog identities at the inspected revision |
| `notches` | Committed semantic notch identities, owning Piece IDs, edge anchors and symbolic profile bindings |
| `endpoint_registrations` | Number of registered topology references in the published snapshot |

A semantic notch carries the creating operation and local tag of its
original edge. Its parameter is exact text such as `"1/3"`. For example,
Undo removes a newly committed notch from the list and Redo restores the
same identity and anchor. Rendering the stored marks and preserving them
through reopen are separate steps of the metadata workflow.

Each row has an `id` assigned when its piece is authored. For example,
moving `waistband` earlier in the authored list keeps its ID. Undo and
Redo restore the original bindings. Removing a piece and adding another
under the same name issues a new ID. A saved draft from before identity
assignment shows null until an authored draft change gives its pieces IDs.
[Project files and save behavior](project-store.md#what-a-drafted-garment-saves)

| Field | What the row reports |
| --- | --- |
| `edge_declaration` | Operation that declares the original boundary, or null for a legacy draft with no binding |
| `edge_edit_operations` | Ordered IDs of authored splits, merges, reversals, deletions and their bridge declarations |

For example, the reference skirt's left back and right back share one
boundary declaration. The front has a different declaration. Re-evaluating
measurements keeps these references. Changing the ordered boundary roles
creates a new declaration.

For example, split the front's `cf` edge, then reverse one fragment. The
second operation extends the saved list. Undo restores the list with only
the split. Redo restores both IDs. A seam-allowance edit keeps those IDs.

A draft edit is checked against the identities it would save. If the
candidate cannot be drawn, the current draft and its identities stay
available. For example, a new piece with an empty boundary is refused
before it receives a saved identity.

| Code | Meaning |
| --- | --- |
| `no_draft` | The current session has no authored draft to inspect |

Run `{"do":"references"}` to see where authored edge references land and
which ones need repair. When the draft has bound topology operations, the
report includes the joined net-boundary ledger for the drawn revision.
For example, the reference skirt's mirrored back contributes its source
journal once. Splitting the front's `cf` edge adds one operation and two
live edges created by that operation, with local tags zero and one.

| Field | What it holds |
| --- | --- |
| `net_topology` | Design, revision, ordered operations, live net edges and piece boundaries |
| `live_edges` | Each live edge's creating operation ID and local tag |
| `piece_boundaries` | Each piece's ID, name and boundary in authored piece order |
| `segments` | Cyclic boundary runs with creating operation ID, tag and direction in the edge's original frame. A run with no authored edge identity appears as null |
| `fold_edge_ref` | The current straight zero-allowance fold edge's creating operation ID and tag. An absent, invalid or retired fold appears as null |
| `structural_inventory` | `known` when every structural Piece validates. Otherwise `unknown` with the first reason |
| `piece_ids` | The validated structural Piece identities in drawing order |
| `cut_copy_plan` | Explicit physical copies validated against the structural inventory, or the first open requirement |
| `copies` | The validated physical copy rows in authored order |
| `piece_id` | The pattern Piece that owns a physical copy |
| `orientation` | A copy in its authored or reflected orientation |
| `material_catalog` | Validated material references with their saved declaration and observation identities |
| `model_candidate` | The result of composing these components with the current Design inputs for inspection |
| `endpoint_registrations` | The number of Piece endpoints registered on the candidate ledger |
| `material_count` | The number of material declarations in the candidate |
| `copy_count` | The number of physical copies in the candidate |
| `first_length_um` | First source arc length for a merge at this revision |
| `second_length_um` | Second source arc length for a merge at this revision |

The skirt back's mirrored boundary traverses the source IDs in reverse
cyclic order and reverses each direction. A merge of adjacent curves
appears once as an edge run. A newly authored slash-and-spread operation
declares the opening as a new edge. Changing the opening width through a
measurement keeps that ID. A saved spread from before opening bindings
can still show a null segment. A spread that separates an existing run
splits that source edge into two runs in the current drawing. For example,
a grade point just above the slash stays on its side of the cloth. A
grade point exactly on the slash needs a first or second choice when
its two endpoints separate. The drawing and its carrier diagnostics
remain available. Earlier spreads with opening IDs alone can still show
the same source edge on both sides until their draft is edited.

A structural Piece needs an assigned identity, a bound boundary, cutting
instructions, a material assignment or explicit unresolved reason, and an
assembly layer. A mirrored piece can inherit its source's layer. For
example, a folded panel at layer −2 and two reciprocal pair members can
pass the structural check. An explicit unresolved fabric is retained as
such. Retiring the panel's fold makes this inventory unknown while the
drawing stays available. Construction lines that lack edge identities
also leave the inventory unknown. A known structural inventory records
the Piece validation before physical copy-plan and release checks.

Within a piece, name every physical copy when you want a complete
copy plan. For example, a piece with quantity two and mirrored-pair
cut instructions can declare the following copies.

```json
{
  "cut_copies": [
    { "name": "left cloth", "orientation": "authored" },
    { "name": "right cloth", "orientation": "reflected" }
  ]
}
```

Each name receives a saved identity on authoring. Reordering the rows
keeps those identities. Separately drafted left and right pieces each
use authored orientation for their physical copies. A missing copy
list leaves the plan open. The draft keeps its quantity, including large
values, without expanding it into physical copies.

The material catalog includes every declared material, including spare
cloth that has yet to be assigned. A release material reference gives
an identity, source, edition and name. The catalog retains open
observations for width, nap, directional print, stripes and checks.
For example, assigning Main cloth to a facing keeps those five
observations open until the corresponding facts are recorded.

For the folded panel and reciprocal pair example, the model candidate
contains four named physical copies and 24 endpoint registrations on
the current ledger. The draft's existing measurements and recipe stay
in the model. The reference report shows the candidate at the current
revision. When the draft validates, the session publishes the Pieces,
copies and material catalog together at that revision. The same
command snapshot holds the authored source and the validated inventory.

For example, widening a fully bound panel keeps the panel and copy
identities while re-evaluating the geometry. A width that makes the
draft impossible to draw leaves the derived inventory open at that
revision. The authored panel and its intended copy stay available for
inspection and repair. Undo restores the previous validated snapshot.
Replacing the panel with a draft that omits its copy list likewise
leaves the derived inventory open. Reopening recomposes it from the
saved measurements, recipe and draft bindings.

## An edit, an undo, and a saved project

```rust
use sc_cli::replay;
use sc_store::{parse, MemoryRepository};

let session = parse(r#"{
  "format": 1,
  "design": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "inputs": [{"token": "waist_girth", "um": 740000}, {"token": "ease_waist", "um": 10000}],
  "recipe": "let garment_waist: length = waist_girth + ease_waist\n",
  "steps": [
    {"do": "evaluate"},
    {"do": "change", "token": "waist_girth", "um": 780000},
    {"do": "evaluate"},
    {"do": "undo"},
    {"do": "evaluate"},
    {"do": "save"}
  ]
}"#).expect("valid text");

let transcript = replay(&session, MemoryRepository::new()).expect("the session runs");
let first_step = "[\n  {\n    \"do\": \"evaluate\",\n    \"result\": [\n      {\n        \"kind\": \"length\",\n        \"name\": \"garment_waist\",\n        \"value\": \"750000\"\n      }\n    ],\n    \"revision\": \"0\",\n    \"step\": 0\n  },";
assert!(transcript.to_text().starts_with(first_step));

// The edit moved the value, and undo restored it.
let value = |at: usize| {
    let step = &transcript.as_list().expect("a transcript")[at];
    let binding = &step.as_object().expect("a record")["result"].as_list().expect("bindings")[0];
    binding.as_object().expect("a binding")["value"].as_text().expect("text").to_owned()
};
assert_eq!(value(0), "750000");
assert_eq!(value(2), "790000");
assert_eq!(value(4), "750000");

// The same session is the same bytes.
let again = replay(&session, MemoryRepository::new()).expect("the session runs");
assert_eq!(again.to_text(), transcript.to_text());
```

A binding's `value` is in the internal unit of its kind: micrometres for a length.

## Saving a Factory Profile from a session

Pass a complete [Factory Profile](factory-profiles.md) as the `profile` object of a
`stage_profile` step, then run `save`. For example, a profile named `cutting-room` with
content version `1.0.0` stages at `profiles/cutting-room/1.0.0.json`. Use that path
and content version when asking for a named DXF draft. A later edition receives a
different path, so the earlier edition remains available to requests pinned to it.

Staging checks cited observations against the project's evidence ledger. A change to an
existing profile needs a higher content version. Repeating an exact edition returns
the same path. Reopening before saving discards the staged edition.

Validation errors point to a recognized field or item position. For example, an invalid
target reports `accepts[0]` and the registered choices. It omits the submitted target text.

If another session saves the project first, `save` reports `stale_project` and keeps
the later files. Reopen the project and apply your edit again.

## Previewing public Factory Profile data

After saving an edition, give its exact identity and version in a replay step.

```json
{"do":"preview_profile_share","profile_id":"cutting-room","content_version":"1.0.0"}
```

For a profile with one target and two known public settings, this is the canonical
`public_profile` payload, including a final newline.

```json
{
  "accepts": [
    "dxf-aama-named"
  ],
  "format": "public-factory-profile-1",
  "parameters": {
    "cut_sew_swap": false,
    "units": "mm"
  }
}
```

The other result field, `sha256`, covers exactly those bytes. The sample digest is
`85544047a4cbfc80be8916f0a32326b379c24bb2a27cf0a669df5206d825614c`. To prepare your
own packet for local review, copy the digest from your preview into the next request.

```json
{"do":"prepare_profile_share","profile_id":"cutting-room","content_version":"1.0.0","sha256":"<digest shown in the preview>"}
```

The command recomputes the public candidate from the saved edition and refuses a different
digest. It returns the project-relative path `profile-review/<digest>.json`. A following
`save` writes exactly the previewed bytes there. An identical packet can be prepared again,
and an existing file with different bytes at that path is protected. The packet awaits
contribution review. See the [public fields](factory-profiles.md#public-share-preview) and
the [review policy](../governance.md#5-what-is-public-and-what-never-is).

## Checking a packet for review

After the contributor has authorized review, give the reviewer the public packet
and the digest from the contributor's preview. In the example below, set
`preview_sha256` to that expected digest.

```text
$ stitchcad verify-profile-share received.json "$preview_sha256"
```

The command reads the packet by itself. It checks the SHA-256, canonical encoding,
registered target order and public fields. A verified packet prints the same public
object and digest as the original preview. A mismatch or invalid format reports a
fixed reason. This check is separate from the human review decisions.

## Preparing a statement for signature

Give the packet, the preview digest and the person's role. For example, prepare the
domain expert's statement in the local review directory.

```text
$ stitchcad profile-share-statement profile-review/received.json "$preview_sha256" domain-expert > profile-review/domain-expert.json
```

Use `contributor`, `domain-expert` or `maintainer`. The command verifies the packet before
printing the unsigned statement. It includes the role, the exact digest and the action.
The contributor's action records consent to share. The expert and maintainer each approve
publication in their own role. A changed packet needs new statements.

When a person approves, they sign their statement with their authorized Ed25519 key.
Set `review_key` to the domain expert's signing key and run OpenSSH.

```text
$ ssh-keygen -Y sign -n stitchcad-profile-share -f "$review_key" profile-review/domain-expert.json
```

The signature goes beside the statement as `domain-expert.json.sig`. The other roles
use `contributor.json.sig` and `maintainer.json.sig`. Keep private keys with their owners.
See the [OpenSSH signing and verification manual](https://man.openbsd.org/ssh-keygen.1).

## Authorizing the packet for review

The contributor signs their consent statement before the packet is handed to a reviewer.
Use the separately trusted signers file described below. At this stage the file needs
the contributor's row and the signature directory needs `contributor.json.sig`.

```text
$ stitchcad verify-profile-share-consent profile-review/received.json "$preview_sha256" review-policy/trusted-signers profile-review > profile-review/for-review.json
```

The resulting file contains exactly the previewed public packet. Send it with the
preview digest for review. A missing, wrong or stale signature leaves stdout empty
and reports the refusal on stderr. Publication requires both review approvals below.

## Checking approvals for publication

The review operator maintains a separate trusted signers file and records the actual
people assigned to the three roles. Write one role and principal per line, followed by
`ssh-ed25519` and that person's public key body. Replace each placeholder below with
the corresponding public key body.

```text
contributor:reina ssh-ed25519 <reina-public-key>
domain-expert:sona ssh-ed25519 <sona-public-key>
maintainer:sam ssh-ed25519 <sam-public-key>
```

The editor or packet sender supplies the statements and signatures. The operator supplies the trust file
from their own records. Use the same principal for one person across roles. The domain
expert and maintainer must have different principals and keys. Removing a key removes
its acceptance for subsequent checks.

```text
$ stitchcad verify-profile-share-approvals profile-review/received.json "$preview_sha256" review-policy/trusted-signers profile-review > profile-review/approved-public.json
```

The command uses the operator's OpenSSH `ssh-keygen` with `-Y verify` support. It checks
the packet, expected digest and all three role signatures. On success stdout contains
exactly the canonical public packet. On refusal stdout is empty, the process exits
nonzero and stderr gives a fixed diagnostic. These steps are local.

## A stale edit is refused

A change can state the revision it was made against. The bus compares that with the Design's revision and refuses
a mismatch, so an edit made against an old state cannot land on a newer one.

The refusal uses `command_revision_stale` and identifies the `expect_revision`
field. Its `details` object names both revisions and lists the command
groups that changed the snapshot in the available audit history.

| Diagnostic field | Meaning |
| --- | --- |
| `details` | Structured context for the refusal |
| `requested_revision` | Revision sent with the edit |
| `current_revision` | Revision the command bus holds |
| `history_from` | Revision at which the current session's audit history starts |
| `changes` | Recorded state changes after the requested snapshot, in audit order |
| `audit_sequence` | Position of a change in audit order |
| `group_id` | Exact committed group that the change applied, undid or redid |
| `revision` | Revision represented after the change |
| `direction` | Null for a new edit, `undo` or `redo` for a history action |
| `commands` | Stable command names in the group's original order |

After reopen, the list covers commands recorded by that session. For
example, if it opens revision 1 and edits to revision 2, a request
against revision 1 reports the new edit and `history_from` of 1.

```rust
use sc_cli::replay;
use sc_store::{parse, MemoryRepository};

let session = parse(r#"{
  "format": 1,
  "design": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "inputs": [{"token": "waist_girth", "um": 740000}],
  "recipe": "",
  "steps": [
    {"do": "change", "token": "waist_girth", "um": 750000},
    {"do": "change", "token": "waist_girth", "um": 760000, "expect_revision": "0"}
  ]
}"#).expect("valid text");

let failure = replay(&session, MemoryRepository::new()).expect_err("revision 0 is stale");
let diagnostic = failure.to_value();
let fields = diagnostic.as_object().expect("a diagnostic");
assert_eq!(fields["failed"].as_text(), Some("command_revision_stale"));
assert_eq!(fields["step"].as_int(), Some(1));
let details = fields["details"].as_object().expect("revision details");
assert_eq!(details["requested_revision"].as_text(), Some("0"));
assert_eq!(details["current_revision"].as_text(), Some("1"));
```

## Reopening keeps the revision count

`save` records the revision and also the highest revision ever issued, because undo can leave the Design below it.
So a reopened Design never reissues a revision it has already used.

```rust
use sc_cli::replay;
use sc_store::{parse, MemoryRepository};

let session = parse(r#"{
  "format": 1,
  "design": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "inputs": [{"token": "waist_girth", "um": 740000}],
  "recipe": "",
  "steps": [
    {"do": "change", "token": "waist_girth", "um": 750000},
    {"do": "change", "token": "waist_girth", "um": 760000},
    {"do": "undo"},
    {"do": "save"},
    {"do": "reopen"},
    {"do": "change", "token": "waist_girth", "um": 770000}
  ]
}"#).expect("valid text");

let transcript = replay(&session, MemoryRepository::new()).expect("the session runs");
let revision = |at: usize| {
    let step = &transcript.as_list().expect("a transcript")[at];
    step.as_object().expect("a record")["revision"].as_text().expect("text").to_owned()
};
assert_eq!(revision(1), "2");
assert_eq!(revision(2), "1"); // undo moved back to 1
assert_eq!(revision(4), "1"); // the reopened Design is at its saved revision
assert_eq!(revision(5), "3"); // 2 was already issued, so the next edit is 3
```

**Undo does not cross a reopen yet.** A reopened Design starts with empty undo and redo stacks.

An accepted edit reports evicted or discarded entries in its
`history` field. At the 256-edit limit, the next edit identifies the
oldest evicted group. After Undo, a new edit identifies the groups from
the former Redo branch in their redo order. The same information is
available in the session trace.

| History field | Meaning |
| --- | --- |
| `history` | Present on an edit that evicts Undo or discards Redo entries |
| `dropped_undo` | Exact evicted group ID, or null |
| `discarded_redo` | Exact former Redo group IDs in application order |

## A drawing and a file

`render` draws from the evaluated values, in the page's frame: x to the right and y down, in whole micrometres, so
nothing rounds. The same values always give the same bytes. **This is a schematic, not a pattern.** It joins points with
straight lines, with no dart, curve or allowance.

```rust
use sc_cli::replay;
use sc_store::{parse, FilePath, MemoryRepository, Repository};

let session = parse(r#"{
  "format": 1,
  "design": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "inputs": [{"token": "width", "um": 100000}, {"token": "depth", "um": 50000}],
  "recipe": "let half: length = width / 2\n",
  "steps": [
    {"do": "render", "outline": [["zero", "zero"], ["half", "zero"], ["width", "depth"], ["zero", "depth"]]},
    {"do": "export", "path": "exports/outline.svg"},
    {"do": "save"}
  ]
}"#).expect("valid text");

let mut disk = MemoryRepository::new();
replay(&session, &mut disk).expect("the session runs");
let saved = disk.read(&FilePath::new("exports/outline.svg").expect("a path")).expect("reads").expect("exported");
assert_eq!(String::from_utf8_lossy(&saved),
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100.000mm\" height=\"50.000mm\" viewBox=\"0 0 100000 50000\">\n<polygon points=\"0,0 50000,0 100000,50000 0,50000\" fill=\"none\" stroke=\"black\" stroke-width=\"500\"/>\n</svg>\n");
```

## When something goes wrong

The program prints one canonical text object and exits nonzero. `failed` is a stable code and `message` is the
reason. When available, `step` gives the step's position and `field` identifies the declaration that caused the refusal.

| Code | Meaning |
| --- | --- |
| `usage` | The command line is wrong, or a file could not be read |
| `session` | The session itself is malformed, or names a step that does not exist |
| `unknown_input` | A step names an input the session does not have |
| `invalid_value` | A value cannot be held |
| `refused` | The command bus refused the change |
| `command_revision_stale` | The edit's revision precondition differs from the current Design |
| `nothing_to_change` | Undo or redo with nothing to move |
| `recipe` | The recipe failed to parse, check or run |
| `solve` | The constraint could not be built |
| `render` | The outline could not be drawn |
| `layer_index_invalid` | A piece's assembly layer is outside the signed 32-bit integer range or has the wrong type |
| `export` | The drawing could not be added to the project |
| `save` | The project could not be saved |
| `reopen` | The project could not be reopened |

A step that fails changes nothing, and the steps before it stay as they were. Nothing in the output depends on the
clock, the locale or the time zone: the operator's authority uses a fixed time, and identities come from a counter.

## How it is checked

Run `cargo test -p sc-cli`. It runs the real `stitchcad` program on a recorded session of
[the reference skirt](reference-skirt.md) twice, under a foreign locale and time zone, and requires identical
transcripts and project files. The same session computes 23 of the book's values, which the test compares with
[the reference skirt](reference-skirt.md) and [the worked examples](formula-language/examples.md), and its four
closure assertions hold.

The two geometry rows of the worked examples, `zip_notch_param` and `dart_apex_depth`, need a constructed edge and
point, so they wait for G2.

## Drafting a garment

A `draft` step names the `style`, the `size` and the `pieces`, and may name the `seams` between them and the `fits` that solve for a length, as [walking and truing](walking-and-truing.md) describes, and the `pockets` and `buttons` that [the trousers](reference-trousers.md) describe, and the `sizes` and `grading` that [grading](grading.md) describes. The `style` is whatever name the design goes by. Every position is a pair of length names: a binding, an input, or `zero`, with a leading `-` to negate one. So the
numbers stay in the recipe and a changed measurement moves every piece. A step that names a length that does not exist stops the session.

| Piece field | What it holds |
| --- | --- |
| `name` | A unique name within the draft. A mirror uses its own name |
| `quantity` | How many to cut |
| `layer_index` | Optional signed 32-bit assembly layer index |
| `cut_instructions` | Cutting side, pairing, fold edge and label data for release review |
| `attachment` | How this piece attaches without a sewing span |
| `start` | The net boundary's first point |
| `edges` | Each edge in turn, counterclockwise: `to`, its allowance `width` naming a length (`zero` for none), its `corner`, `first` and `second` when it is a Bézier, `through` when it is an arc, and a `name` for [what holds it](stable-references.md) |
| `grain` | A list holding one grainline, which is a list of two points |
| `internal` | A list of internal lines, each a list of two points, or an arc as `from`, `through` and `to` |
| `notches` | Each notch, as [a place on a named edge](stable-references.md), or as the point on the cut line and a point it aims at |
| `labels` | Each label, as `at` and `text` |
| `darts` | [Closures](closures.md): each with `name`, `near`, `far`, `apex`, and optionally `intake` |
| `tucks` | Each with `name`, `from`, `to`, and optionally `intake`, `from_end` and `to_end` |
| `pleats` | The same as a tuck |
| `gathers` | Each with `name`, `from`, `to` and `gathered_to` |
| `slash_spreads` | Each with `name`, `pivot`, `slash_to` and `spread`, applied to the boundary in order |
| `mirror_of` | Instead of a boundary: this piece mirrors an earlier one across x = 0, taking its lines, grain and notches, with `labels` of its own |

A draft request with repeated piece names returns `duplicate_piece` on `pieces` and names the
repeated piece. The draft stays at its current revision.

Assembly layers are saved with the draft. For example, give an inner panel
`"layer_index": -2`. A facing that mirrors it inherits layer −2. A mirrored
lining can declare `"layer_index": 0` to choose a separate layer. When a
piece has no declared or inherited layer, inspection reports an open value.
Layer indices describe intended assembly order. [Piece ontology](ontology.md#41-piece)

A notch becomes a vertex of the cut line, so no writer can lose it between two chords. Its named position comes from straight arithmetic and can land a hair from where the offset's
joins put the cut line, so it moves onto that line. More than `NOTCH_REACH` away, which is 0.1 mm, it is refused as a wrong notch.

A named `single` or `double` cut notch can use [logical Factory Profile bindings](factory-profiles.md)
in place of its authored `depth`. The draft places each anchor on the cut line and retains
its inward direction. A double still specifies `spacing`. Mirroring a piece reflects the
anchors and directions and copies their logical references. Drills use their own `inset`.

```json
{
  "name": "side-match",
  "edge": "side",
  "at": "1/2",
  "profile_bindings": {
    "style": "00000000000000000000000001",
    "sample": {
      "depth": "00000000000000000000000002",
      "width": "00000000000000000000000003"
    },
    "production": {
      "depth": "00000000000000000000000004",
      "width": "00000000000000000000000005"
    },
    "encoding": "00000000000000000000000006"
  }
}
```

`draft_pattern` and the session `draft` step accept this entry in a piece's `notches` list.
Use the session steps `save`, `reopen`, then `draft` with no pieces to recover the same
binding identities in a canonical export. A physical export requires preparation against
a selected profile.

| Export field | What it holds |
| --- | --- |
| `format` | `canonical`, `dxf`, `pdf`, `profile_dxf_draft`, `profile_hpgl_draft` or `profile_pdf_preview` |
| `semantics` | For `dxf`, which line is on the cut layer: `cut_as_1` or `sew_as_1`. There is no default, because the wrong one cuts a whole order short |
| `layout` | For either PDF format, choose `a0`, `a0_tiled`, `a3_tiled` or `a4_tiled` |
| `factory_profile` | The project file and exact Factory Profile pin for a profile export |
| `roll_width_um` | For HPGL, the usable width of the roll in whole micrometres |

```rust
use sc_cli::replay;
use sc_store::{parse, FilePath, MemoryRepository, Repository};

let session = parse(r#"{
  "format": 1,
  "design": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "inputs": [{"token": "width", "um": 200000}, {"token": "height", "um": 100000}, {"token": "allowance", "um": 10000}],
  "recipe": "let inset: length = allowance - 5 mm\n",
  "steps": [
    {"do": "evaluate"},
    {"do": "draft", "style": "sample", "size": "M", "pieces": [{
      "name": "panel", "quantity": 2, "start": ["zero", "zero"],
      "edges": [
        {"to": ["width", "zero"], "width": "allowance", "corner": "miter"},
        {"to": ["width", "height"], "width": "allowance", "corner": "miter"},
        {"to": ["zero", "height"], "width": "allowance", "corner": "miter"},
        {"to": ["zero", "zero"], "width": "allowance", "corner": "miter"}
      ],
      "grain": [[["inset", "inset"], ["inset", "height"]]],
      "notches": [[["height", "-allowance"], ["height", "-inset"]]]
    }]},
    {"do": "export_pattern", "format": "canonical", "path": "exports/panel.json"},
    {"do": "save"}
  ]
}"#).expect("valid text");

let mut disk = MemoryRepository::new();
replay(&session, &mut disk).expect("the session runs");

// A session draws the panel 1 cm larger on every side, and its notch is now a vertex of that cut line.
let written = disk.read(&FilePath::new("exports/panel.json").expect("a path")).expect("reads").expect("exported");
let pattern = sc_artifacts::from_canonical_text(&String::from_utf8(written).expect("text")).expect("reads back");
let panel = &pattern.pieces[0];
let xs: Vec<i64> = panel.cut.iter().map(|at| at.x()).collect();
assert_eq!((xs.iter().min(), xs.iter().max()), (Some(&-10_000), Some(&210_000)));
assert!(panel.cut.contains(&panel.marks[0].at));
```

Exporting also writes `<path>.record.json`, which the writer's own chapter describes: [canonical](canonical-artifacts.md), [DXF](dxf-output.md) or [PDF](pdf-output.md). The step's result in the transcript is the file's digest.

### Preparing a drawing for a Factory Profile

The Rust session runner's `prepare_profile_draft` takes a validated profile, artifact target and
the candidate and solver budgets. It requires the caller's Generate authority. Each concrete
candidate evaluates the current session inputs and draws the pieces before checking the cut
boundaries. The result carries the drawing that passed and the earlier rejection reasons.
For example, the reference skirt can reject a 1 mm cutting width and accept a second choice
of 1520 mm. The check leaves the Design and the session drawing in place and creates no files.
See [Factory profiles](factory-profiles.md#checking-alternate-candidates) for the diagnostic fields.

### Exporting a Factory Profile DXF draft

After drafting, use the saved Factory Profile's project path and its exact identity and versions.

```json
{
  "do": "export_pattern",
  "format": "profile_dxf_draft",
  "path": "exports/factory.dxf",
  "factory_profile": {
    "path": "profiles/factory-a.json",
    "profile_id": "factory-a",
    "schema_version": "2.0",
    "content_version": "1.3.0"
  }
}
```

The session reads the saved profile and its evidence ledger. It reruns the current drawing and
tries up to 16 candidates within the solver's default work budget. It uses the selected format
values and checks any declared cutting width and knife radius. For example, it can select
millimetres for the named writer after trying a centimetre choice that the writer cannot serialize.
An open unit instead returns its field and asks for an observation. Plotter pens are outside
the DXF input scope.

For named DXF composition, add `layers` inside the same `factory_profile` object.
Each entry identifies its source and supplies a typed declaration. The export can compose
its format, allowance, cutting limits, material shrinkage and emitted notch geometry, along
with fields that applicable rule conditions read.
Use `hard_restriction`, `preference` or `default`.
The pinned profile supplies the factory override.
For example, these layers express a millimetre requirement and a job preference.

```json
{
  "layers": [
    {
      "layer": "hard_restriction",
      "source": "design unit requirement",
      "parameter": {"name": "units", "type": "enum", "state": "choice", "domain": ["mm"]}
    },
    {
      "layer": "preference",
      "source": "job format",
      "parameter": {"name": "units", "type": "enum", "state": "preference", "domain": ["mm", "cm"],
                    "value": "mm", "provenance": "Job setting"}
    }
  ]
}
```

For a factory that supports both units and prefers centimetres, this example uses the job's
millimetre preference. The `factory_composition` record names the selected, restricting,
overridden and excluded sources. A fixed conflicting value names both sources and stages
neither file. A factory with open units still needs an observation. See [Factory Profiles](factory-profiles.md).

A Boolean restriction stays in effect during retries. For example, `cut_sew_swap` restricted
to `false` refuses an export whose downstream allowance requires the sew boundary on `CUT`.
Likewise, a 1 mm cutting width remains the limit for every candidate. A layer applies to a
spline policy read by a named DXF rule. Only a PDF rule reading the same policy leaves the
named DXF draft independent of that layer.

The draft is unapproved and carries the checked fields in its companion record. When the drawing
uses notches and the profile leaves their geometry open, the draft omits the notch strokes and names
the affected pieces in the record. An open allowance policy also omits the cut boundary and its
notch strokes, with the sew boundary retained. A profile effect of `blocks_all` refuses a draft
that uses the corresponding open field. A resolved downstream allowance uses the sew boundary
on the cut layer and leaves the allowance to the receiver.
A resolved slit uses the profile depth along the authored mark direction. A V also uses the
profile's explicit width. A notch layer applies when the draft writes these marks. A downstream
allowance or an open allowance that omits its cut boundary leaves that notch layer unused.
If the included cut contour contains a named notch with logical bindings, add
`"notch_context": "sample"` or `"notch_context": "production"` inside `factory_profile`.
The field selects the dimensional declarations for bound marks. A job layer applies to a
notch declaration read by those roles or by an active target rule. The companion records
the used roles and layer decisions, and the draft shows an omission if a mark remains open.
Open shrinkage badges the uncompensated drawing and names the
required observation. A recorded pair compensates the exported coordinates after drafting.
For example, positive X shrinkage enlarges the X dimensions before the final width check.
The knife-radius check uses the compensated source bends.
When material layers select a pair, the same export stage uses it. For example, a job can
select `[1, 0]` within a treatment restriction. The draft compensates one percent in X and
the companion names the selected source. An open factory observation still needs an answer.
The next `save` persists both export files together. A failed path or profile check stages
neither file. See [DXF output](dxf-output.md).

### Checking named DXF inputs for production

Save the selected Factory Profile edition and draft the design. Run the
`check_profile_release` replay step or MCP tool with the `dxf-aama-named` target
and the exact saved profile pin.

```json
{
  "do": "check_profile_release",
  "target": "dxf-aama-named",
  "factory_profile": {
    "path": "profiles/factory-a/1.3.0.json",
    "profile_id": "factory-a",
    "schema_version": "2.0",
    "content_version": "1.3.0"
  }
}
```

The check evaluates the current design with the named DXF candidate search and
the production policy column. It uses production notch dimensions and the used
material and allowance declarations. For example, a 110 mm panel can pass after
the solver rejects a 100 mm width choice and selects 111 mm. A used open material
value returns its field and asks for an observation.

The result is an unapproved policy record with the selected inputs, design revision,
and the SHA-256 of the saved profile's canonical content. The operation retains the
current project and drawing. The [release contract](release-contract.md) specifies
the later package and approval steps.
An unresolved drawing reference, such as a notch on a deleted edge, must be
repaired before the production check runs. Use `list_references` to see the
orphaned carrier, repair it and draft again.

### Exporting a Factory Profile HPGL draft

Use the draft step first. Give the plotter roll's usable width and a saved profile
that accepts `plt`. This example uses a 1,520 mm roll.

```json
{
  "do": "export_pattern",
  "format": "profile_hpgl_draft",
  "path": "exports/factory.plt",
  "roll_width_um": 1520000,
  "factory_profile": {
    "path": "profiles/plotter/1.0.0.json",
    "profile_id": "plotter",
    "schema_version": "2.0",
    "content_version": "1.0.0"
  }
}
```

Save to write the plot and its companion. The profile supplies known, assumed or preferred
cut and draw pens from 1 through 255. The draft needs a notch or drill pen when
it plots that mark. Assumed and preferred pens are visible on each piece and in the record.
An open pen map needs a human observation before the file can be written. The
draft checks the selected cutting width across each piece's grain and the
minimum knife radius on retained source bends. For example, a 5 mm source bend
can meet a 5 mm minimum. A 6 mm minimum refuses the same piece. A bounded
width choice can try another value if its first candidate is too narrow.
The companion records the actual scalar selections and any replaced preference. The plot marks
assumed scalar values and scalar preferences involved in the accepted candidate. A recorded X/Y shrinkage pair
compensates the exported geometry before these checks. For example, 20% shrinkage
on both axes turns a 10 mm span into 12.5 mm and a retained 5 mm bend into 6.25 mm.
The draft labels an assumed pair. An open pair that permits drafting plots the
uncompensated geometry with a visible notice and retains the observation request.

If an unresolved allowance policy permits drafting, the plot keeps the sew lines,
grain, labels and independent drills and shows **CUT CONTOUR OPEN**. The cut contours
and their notches are omitted. Only the pens used for the retained paths are required.
An allowance policy that blocks all artifacts refuses both files. Resolved HPGL
allowance selects the cut pen's contour. With `included`, it plots the boundary
with the drafted allowance and its cut notches. With `excluded`, it plots the net
boundary, leaves cut notches out, and shows **ALLOWANCE ADDED DOWNSTREAM**. Width
and knife limits test the selected contour.

When a full cut contour carries notches and their profile geometry is open, a
permitted draft keeps the cut contour and independent drills. It shows **UNRESOLVED
NOTCHES OMITTED**. The companion lists the affected pieces and observation request.
A policy that blocks all artifacts refuses both files. A resolved `slit` uses the recorded
depth. A `V` also needs a width. On a horizontal notch, 6.25 mm depth and 4 mm width
plot as 250 and 160 plotter units. The writer refuses a V whose mouth collapses at plotter resolution.
[HPGL output](interchange-dialects.md)

For a cut contour with bound notches, set `factory_profile.notch_context` to
`sample` or `production`. The pinned profile supplies the used dimensions.
An open sample observation can leave the production review ready. A draft whose
bound marks are all omitted requires only the pens for its remaining geometry.

### Checking HPGL inputs for production

Draft the design and save a Factory Profile edition that accepts `plt`. Give the
check the receiving plotter's usable roll width in whole micrometres.

```json
{
  "do": "check_profile_release",
  "target": "plt",
  "roll_width_um": 320000,
  "factory_profile": {
    "path": "profiles/plotter/1.0.0.json",
    "profile_id": "plotter",
    "schema_version": "2.0",
    "content_version": "1.0.0"
  }
}
```

The check uses production notch dimensions and the pens the plot would use.
An unused drill needs no pen assignment. A missing notch pen blocks a plot
that includes a notch. The accepted candidate must meet the profile cutting
width and retained bend limits and fit its placed footprint on the given roll.
An open material or allowance value used by production blocks the check. The
returned unapproved record includes the roll width, used pens and saved profile
digest. It writes no plot or companion.

### Exporting a Factory Profile PDF preview

After drafting, pin a profile that accepts `pdf-a0` and choose a PDF layout. This
example uses a tiled A4 preview.

```json
{
  "do": "export_pattern",
  "format": "profile_pdf_preview",
  "path": "exports/paper-review.pdf",
  "layout": "a4_tiled",
  "factory_profile": {
    "path": "profiles/paper-review/1.0.0.json",
    "profile_id": "paper-review",
    "schema_version": "2.0",
    "content_version": "1.0.0"
  }
}
```

Save to write the PDF and companion. The printed scale square is 100 mm per side.
A centimetre profile changes the label to 10 cm per side. An open units field blocks
the preview even if the profile offers a default. The page notice and companion
show the assumptions or preferences that the preview used.

For example, an open allowance in the pinned profile leaves the sew drawing and
marks the page **CUT CONTOUR OPEN**. Resave the observation in a higher profile
version and pin that edition to review the resolved contour. [PDF output](pdf-output.md#factory-profile-previews)

If the included cut contour contains a named notch with logical bindings, add
`"notch_context": "sample"` or `"notch_context": "production"` inside `factory_profile`.
This selects the dimension declarations for the preview. The pinned preview keeps
its unapproved notice in either case. [Bound notch settings](pdf-output.md#factory-profile-previews)

### Checking PDF inputs for production

Draft the design and save a Factory Profile edition that accepts `pdf-a0`.
Give the production check the paper layout you intend to use.

```json
{
  "do": "check_profile_release",
  "target": "pdf-a0",
  "layout": "a4_tiled",
  "factory_profile": {
    "path": "profiles/paper-review/1.0.0.json",
    "profile_id": "paper-review",
    "schema_version": "2.0",
    "content_version": "1.0.0"
  }
}
```

The check uses production notch dimensions and the layout's true scale. It
reports the paper size, tile overlap and 100 mm scale square. An unresolved
allowance can produce a marked preview, but it blocks the production check
when the drawing uses it. The check returns an unapproved record and the
saved profile digest. It writes no PDF or companion.

For each target, `artifact_hashes` reports the SHA-256 and `byte_length`
of the output and its canonical companion. For HPGL the member paths are
`artifacts/pattern.plt` and `artifacts/pattern.plt.record.json`. Both files
are generated in memory. To reproduce the companion checksum from the result,
remove `artifact_hashes` and serialize the remaining object with sorted keys,
two-space indentation, LF line ends and a final newline.

### Preview the quote pack inventory

After a `draft` step, add `{"do":"preview_quote_pack"}` to the session.
Through the API or MCP, call `preview_quote_pack` with `{}` after drawing.
The result includes the design identity and revision, the draft description's
SHA-256 and the draft style. Pieces appear in name order with their size,
per-garment cut quantity and fabric assignment from `release_materials`.

For example, if the size M panel has a cut quantity of two and an assignment
to Main cloth, its row reports two and gives the material source and exact
revision. A facing whose fabric is open retains its authored reason, such as
“choose facing cloth”. Its assignment appears in `blocking_fields`. A zero
cut quantity also produces a blocker. An inventory with named sizes,
positive quantities and declared fabrics has `inventory_state` set to `known`.

The preview writes no files. The readiness result covers one garment.

| Field | What it holds |
| --- | --- |
| `inventory_state` | `known` when the piece list has named sizes, positive cut quantities and assigned fabrics. Otherwise `unknown` |
| `blocking_fields` | The draft fields that need an authored value or a repaired reference |
| `package_completeness` | Whether the required per-garment quote data passed its checks |

#### Include order quantities

Pass the order's size counts on the quote request. For example, for a draft
with sizes S, M and L, request 24 small and 36 large garments like this:

```json
{"do":"preview_quote_pack","order_quantities":{"S":24,"L":36}}
```

The API and MCP take `{"order_quantities":{"S":24,"L":36}}` as their arguments.
The report lists S and L in the draft's declared size order and gives
`total_quantity` as 60. Omitted sizes are absent from the order rows. A
draft without a size set accepts its drawn size. Counts must be positive
whole numbers for declared sizes, with a total that fits a signed 64-bit
integer. The JSON reader refuses fractional numeric literals before running
the quote. An empty object, unknown size, nonpositive count or overflowing
total returns `invalid_input` for `order_quantities`.

The counts belong to the quote request. The draft's piece quantities,
size chart and revision remain intact. For example, a piece with a cut
quantity of two still lists two cuts per garment. Omit `order_quantities`
for the usual quote preview and export.

#### Points of measure by size

The preview evaluates the garment bindings named by the draft's
`release_ease` mappings at every declared size, in size-set order. Without
a size set, it evaluates the drawn size. For example, a mapping from body
waist to garment waist with 40 mm ease gives targets of 740, 780 and 825 mm
at body waist values of 700, 740 and 785 mm. The report records whole
micrometres, the ease set's source and revision, and the recipe method.

The values are targets calculated from the recipe. Physical observations and
points measured on grade-rule geometry belong to their own measurement sources.
An absent or empty ease mapping list leaves the POM section open. An invalid
size input or mapping returns a diagnostic naming the affected size.

Add measurement instructions to a mapping when the factory needs to check
the target. This entry names two garment landmarks, a procedure, and a
symmetric tolerance in whole micrometres. For a circumference, both
landmark names can identify the same level.

```json
{
  "body": "waist_girth",
  "garment_pom": "garment_waist",
  "ease": "ease_waist",
  "fit": "semi",
  "measurement": {
    "landmarks": ["finished waist", "finished waist"],
    "procedure": "Measure around the closed waist without stretching.",
    "tolerance_um": 3000
  }
}
```

The preview displays these instructions once beside the size chart. A
mapping can supply a recipe target while its missing instructions remain
open and appear in `blocking_fields`. A malformed instruction is refused.

| Field | What it holds |
| --- | --- |
| `points_of_measure` | Garment POM targets by size, or an open state |
| `recipe_regeneration` | Each target was evaluated with that size's recipe inputs |
| `measurements_um` | A garment binding and its target in whole micrometres |
| `measurement` | Optional authored landmarks, procedure and tolerance for one garment POM |
| `tolerance_um` | Maximum permitted difference on either side of the target in whole micrometres |

#### Stitch settings by seam

Add `"stitch":{"type":"301 lockstitch","spi":"8.5"}` to a named seam
to include it in the quote pack. An SPI value is a positive whole number
or exact decimal text. For example, `"8.50"` is reported as `"8.5"`.
The preview shows the names of the pieces the seam joins and its stitch
settings. Missing settings remain open. A seam with an unresolved drawing
reference stays open until the reference is repaired.

| Field | What it holds |
| --- | --- |
| `stitch` | Authored stitch type and density for one seam |
| `spi` | Stitches per inch, returned as exact decimal text |

#### Seam allowances by edge

The preview reports the current allowance width and configured corner treatment
for each piece boundary segment. A 10 mm named edge shows 10,000 µm.
A fold with zero allowance shows zero. After splitting an edge and changing
one child's allowance, the quote lists both current child edges and their
own widths. A merged edge with different widths along it retains a row for
each segment.

Named segments carry their current edge names. An unnamed segment has a
null name and still carries its width. Mirrored pieces list their inherited
allowances in source boundary order.

| Field | What it holds |
| --- | --- |
| `seam_allowances` | The current allowance rows keyed by piece name |
| `segment` | The position of the segment in the boundary, starting at one |
| `width_um` | The offset allowance in whole micrometres |

#### Placed notions and quantities

Declare quantity in `release_notions` against each placed button, centred
zipper or hook-and-bar closure. For example, a button named `waist` on a
single-copy pair of pieces needs one button. The quote reports the
placement and the stated quantity. If the count is missing, the row
remains open and the expected count stays visible when it can be derived.
Repeated physical copies remain open until the copy allocation is known.
Use an explicit empty inventory for a draft with no hardware.
[Hardware declarations](#previewing-the-release-manifest)

#### Style ID, issue date and version

Include `quote_issue` in an explicit draft when you issue a quote pack.
It records the style ID and version you assign, and a calendar date in
year-month-day order. The preview copies the authored issue information
and carries the exact design revision and draft digest alongside it.

```json
{
  "quote_issue": {
    "style_id": "SK-04",
    "version": "sample B",
    "issue_date": "2026-12-04"
  }
}
```

An undated draft leaves its issue information open. An invalid date or a
blank style ID or version is refused before the draft is saved.

| Field | What it holds |
| --- | --- |
| `quote_issue` | Authored style ID, pack version and issue date |

#### Check quote readiness

A passed preview has positive cut quantities, named sizes, material
assignments, a recipe POM chart with instructions, stitch settings for drawn
seams, edge allowances, a declared notions inventory and authored issue
data. The seam walks must agree with the declared ease and the draft must
have resolved references. The quote remains unapproved and preserves its
design revision for review.

A blocked preview includes the fields that need work. For example,
`seams[side].walk` means the side seam differs from its declared ease.
Its walk report includes both sewn lengths and the unexplained difference.
When an edit orphans a reference, the repair list names the affected source.

| Field | What it holds |
| --- | --- |
| `quantity_scope` | The cut and notion quantities are per garment |
| `order_quantities` | Optional order rows by size and their checked total |
| `total_quantity` | The sum of the ordered garment counts |
| `reference_repairs` | The draft references that need repair before the quote passes |

| Code | Meaning |
| --- | --- |
| `invalid_input` | The order request includes an invalid count or size, an overflowing total or an unknown setting |

#### Save a checked quote pack

After drawing, add `{"do":"export_quote_pack"}` followed by `{"do":"save"}`.
Through the API or MCP, call `export_quote_pack` and then `save_project`.
The export checks the current draft and stages two files. The exact
canonical JSON goes to `exports/quote-<sha256>.json`. Open the matching
`exports/quote-<sha256>.html` in a browser to read or print the quote. It
shows the authored issue, piece quantities, fabrics, measurement targets
and procedures, stitch settings, edge allowances and notions. Lengths
display in millimetres. Both files describe one garment and carry the
unapproved status. If the order has quantities, pass the same object on
`export_quote_pack`, for example `{"order_quantities":{"S":24,"L":36}}`
as the API or MCP arguments. The saved files include the checked counts and
the printable document shows the **Order quantities** table above the
per-garment inventory. The receipt gives both paths and each file's SHA-256.

Repeating the export with identical content reuses the saved files. A
blocked quote reports the open fields. Conflicting bytes at either path
refuse the whole export and stay in the project for inspection.

| Field | What it holds |
| --- | --- |
| `document_path` | The project-relative path of the printable quote |
| `document_sha256` | SHA-256 of the exact HTML bytes |

### Previewing the release manifest

Use the same arguments as a production check and set the replay step or MCP
tool to `preview_release_manifest`. For example, take the tiled A4 request
above and change the replay step to `"do": "preview_release_manifest"`.

The preview shows the nine [release manifest fields](release-contract.md#2-the-manifest-field-by-field).
For a size M panel with cut quantity one, the result records the panel and its
quantity against the current design revision. It uses the file hashes from the
same production writer and preserves an assumed shrinkage pair and its
disposition. The preview leaves package completeness pending and retains the
detached approval binding.

The preview validates a draft's `sizes` declaration against its current input
names and records it at the design revision. For example, a declaration of
S, M and L with an M sample puts all three names in `declared_sizes` and M
in `artifact_sizes`. A draft with no size declaration reports an unknown
size set. A declared size whose override names a missing input returns
`release_size_scope_invalid`.

Use `release_ease` to identify a revisioned ease set and its body-to-garment
mappings. For the skirt's hip, the 980 mm body input and 40 mm of ease produce
the 1,020 mm garment hip POM. This example declares a semi-fitted intent.

```json
{
  "release_ease": {
    "id": "0000000000000000000000000A",
    "source": "0000000000000000000000000B",
    "revision": 7,
    "mappings": [
      { "body": "hip_girth", "garment_pom": "garment_hip", "ease": "ease_hip", "fit": "semi" }
    ]
  }
}
```

The recipe's garment POM must equal the recorded body input plus the named,
evaluated ease. The fit is `close`, `semi` or `loose`. Negative ease needs a
`compression_provenance` ULID supplied by the design author. When the draft
declares no body-to-garment ease mappings, give an empty `mappings` list with
its set identity and revision. An omitted set appears as a production blocker
at `inputs.ease_set`. A malformed set or a mapping that disagrees with the
recipe returns `release_ease_scope_invalid`.

To bind material references, add `release_materials` to an explicit draft
description with its pieces. This example assigns revision 7 of the main
cloth to the panel and keeps the facing assignment open.

```json
{
  "release_materials": {
    "declarations": [
      {
        "id": "0000000000000000000000000A",
        "source": "0000000000000000000000000B",
        "revision": 7,
        "name": "Main cloth"
      }
    ],
    "assignments": {
      "panel": { "material_id": "0000000000000000000000000A" },
      "facing": { "unresolved": "Choose facing cloth" }
    }
  }
}
```

Save and reopen to retain the references in the drawing description. The
manifest identifies the used material revisions, their source identities and
the piece assignments. An omitted assignment remains open. A reference to a
missing declaration or piece returns `release_material_scope_invalid` before
the draft edit takes effect.

Add `cut_instructions` inside a piece to declare its cutting side, mirroring,
fold edge and label data. For example, a panel cut face up on a named fold
can carry this instruction.

```json
{
  "cut_instructions": {
    "cutting_side": "face",
    "mirroring": "single",
    "fold_edge": "place_fold",
    "fabric": "Main cloth",
    "colorway": "Natural"
  }
}
```

The fold edge must be a live straight boundary edge with zero allowance.
Use a null fold edge for a piece cut flat. Use `mirrored_pairs` with an even
cut quantity, or give the named members reciprocal `companion` and
`handedness` values and equal quantities. For example, the left member can
declare `{"handedness":"left","companion":"right"}` in its mirroring field.
Use `wrong_side` to cut with the wrong side up. The preview takes name, size
and cut quantity from the drawing and adds the declared fabric and colorway.
A piece with no instructions remains open in the cut plan. If an edge edit
retires the fold, the edited drawing remains available and preview returns
`release_cut_scope_invalid` until the cut instructions bind a current edge.

The preview walks the current spans and records the pieces they account for.
For example, matching 90 mm seam sides give a 90,000 µm walk on both pieces.
Give an interfacing piece `"attachment": {"method":"fused","to":"waistband"}`
to declare its non-sewn attachment to the drawn waistband. A piece with neither
account remains open. A malformed attachment or a seam that misses its declared
ease beyond the 20 µm walk tolerance returns `release_sewing_scope_invalid`.

Use `release_notions` on an explicit draft to declare hardware counts. With
one cut copy of each participating piece, one named pair needs one button.
This entry names the existing `waist` placement.

```json
{
  "release_notions": [
    { "kind": "button", "closure": "waist", "quantity": 1 }
  ]
}
```

The preview includes the actual placement, button size and derived hole length.
It reports a missing count as open and refuses a count that disagrees with a
single-copy placement. Repeated cut copies keep the count open until the
physical copy allocation is declared. For a draft with no placed hardware,
an explicit empty list records an empty inventory.
The full buttonhole span must stay inside the named piece's sew boundary.

For a centred zipper, declare its placement separately from its quantity. On
the reference skirt, the `cb` seam starts at the waist on both back pieces and
the recipe evaluates `zip_len` to 180 mm.

```json
{
  "release_fasteners": [
    { "name": "centre_back", "kind": "centred_zipper", "seam": "cb", "length": "zip_len" }
  ],
  "release_notions": [
    { "kind": "centred_zipper", "closure": "centre_back", "quantity": 1 }
  ]
}
```

A centred zipper uses one named zero-ease seam between two pieces. Both sides
must run straight and have enough length for the opening. It starts at the
seam's `from` point on each side. The preview records the evaluated length and
both openings' coordinates in micrometres. A second zipper on the same seam,
an absent seam, or a length that cannot fit returns
`release_notions_scope_invalid`. Declare any zipper stop notches in the pieces'
mark lists for the cut and plot exports.

A hook and bar can share one physical cut copy, as they do on the reference
skirt's waistband. Give each component a piece, attachment point and direction.
For a placement in the middle of the overlap, add these bindings to the skirt
recipe.

```text
let band_hook_x: length = band_cb_left + wb_extension / 2
let band_bar_x: length = sa_cb + wb_extension / 2
let band_closure_y: length = sa_waist + wb_width / 2
```

```json
{
  "release_fasteners": [
    {
      "name": "band_closure",
      "kind": "hook_and_bar",
      "hook": {
        "piece": "waistband",
        "at": ["band_hook_x", "band_closure_y"],
        "toward": ["band_right", "band_closure_y"]
      },
      "bar": {
        "piece": "waistband",
        "at": ["band_bar_x", "band_closure_y"],
        "toward": ["sa_cb", "band_closure_y"]
      }
    }
  ],
  "release_notions": [
    { "kind": "hook_and_bar", "closure": "band_closure", "quantity": 1 }
  ]
}
```

Keep the zipper and waistband declarations in the same lists to review both.
Each attachment must sit inside its piece's sew boundary, clear of the 10 µm
boundary tolerance. Two components on the same piece must have distinct
locations. A component's direction runs from its attachment toward its second
point. On single-copy pieces one inventory unit means one hook plus one bar.
The preview shows both evaluated attachment points and directions in the flat
pattern. Physical fit and sourcing require separate evidence.

## Preparing a PDF release candidate

After saving the Factory Profile and drafting a complete construction, use
`prepare_release` with its exact saved pin and the paper layout.

```json
{
  "do": "prepare_release",
  "target": "pdf-a0",
  "layout": "a4_tiled",
  "factory_profile": {
    "path": "profiles/workroom/1.0.0.json",
    "profile_id": "workroom",
    "schema_version": "2.0",
    "content_version": "1.0.0"
  }
}
```

The supported PDF package draws one size with full seam allowances and
printable ASCII drawing labels. Its hardware inventory can be empty or
contain checked buttons, centred zippers and hook-and-bar sets. The draft must
declare its size scope, ease set, material
assignments, cutting instructions and sewing accounts. For a two-panel item,
declare both pieces in the joining seam and give both a material and cut plan.

For a piece cut on the fold, name its zero-allowance edge in
`cut_instructions.fold_edge`. The PDF marks that run with a dash-dot guide
and tells the reader to place it on the fold. For a 60 mm vertical fold with
10 mm perpendicular seam allowances at both ends, a mitered outline puts
the guide between the outer cut endpoints, 80 mm apart before compensation.
The PDF companion and manifest record the actual guide endpoints in `fold_guides_um`.

For a button, supply the two locations in `buttons` and one matching entry in
`release_notions`. For example, a 10 mm button with a 2 mm policy allowance
has a 12 mm hole starting where `hole.at` specifies, along `hole.toward`.

```json
{
  "buttons": [{
    "name": "waist",
    "size": "button_diameter",
    "policy": ["hole_extra"],
    "button": { "piece": "front", "at": ["button_x", "waist_y"] },
    "hole": { "piece": "facing", "at": ["hole_x", "waist_y"], "toward": ["hole_aim_x", "waist_y"] }
  }],
  "release_notions": [{ "kind": "button", "closure": "waist", "quantity": 1 }]
}
```

The PDF shows an X at the button centre and a capped line for the hole. Its
companion records the centre and two hole endpoints in `button_pairs_um`.

For a centred zipper, declare its seam and recipe length in `release_fasteners`
and one matching zipper in `release_notions`. The two pieces each need one cut
copy. The PDF carries the directed opening on each sew boundary. Read from the
filled square at the start to the open square at the stop. The companion's
`zipper_openings_um` field has the rendered coordinates, including any selected
material compensation. The notion record retains the declared recipe length.

The prepared PDF derives its printed labels from the checked cut plan. The
piece caption gives the size and cut quantity. Its second line gives the
fabric, colorway, cutting side, and any mirrored pairing or fold instruction.
The companion records each printed second line in `cut_labels`.
The regular draft and PDF preview continue to show the authored text.

For a hook and bar, supply each component's attachment and direction in
`release_fasteners` and one matched set in `release_notions`. Both marks
may appear on the same piece, such as a waistband. The PDF labels them
**H** and **B** and points an arrow in each specified direction.
The companion records the positions and directions in `hook_and_bar_um`.

Preparation checks the production policy and completeness, compares two
renders byte for byte, and stages the PDF, companion and canonical manifest.
It returns `manifest_path` and `package_identity`. Run the `save` step to
persist all three together. The manifest's SHA-256 digest names the candidate
directory. A retry of the same request reuses the exact candidate. A changed
design or export creates a new digest, with the earlier candidate intact.
Package preparation records machine checks and leaves the approval detached.

### Preparing a named DXF release candidate

For a flat construction, select `dxf-aama-named` and a saved profile
that accepts named R12 DXF. Give the profile pin without a paper layout.

```json
{
  "do": "prepare_release",
  "target": "dxf-aama-named",
  "factory_profile": {
    "path": "profiles/workroom-dxf/1.0.0.json",
    "profile_id": "workroom-dxf",
    "schema_version": "2.0",
    "content_version": "1.0.0"
  }
}
```

This package requires the full cut contour on the `CUT` layer. Set the profile
line swap to false and include seam allowances in the contour. A profile that
puts the sew boundary on `CUT` can still be inspected using
`check_profile_release`, including when the receiver generates allowances
downstream. Preparation refuses both representations for this package scope.
The saved candidate contains the canonical manifest, named DXF and provenance
companion. Each piece block carries its checked cut-plan label as `TEXT` above
the contours. The companion records that text in `cut_labels`.

### Preparing an HPGL release candidate

Select `plt` and give the usable roll width in whole micrometres. For a 320 mm
roll and a saved plotter profile, the step reads as follows.

```json
{
  "do": "prepare_release",
  "target": "plt",
  "roll_width_um": 320000,
  "factory_profile": {
    "path": "profiles/workroom-plot/1.0.0.json",
    "profile_id": "workroom-plot",
    "schema_version": "2.0",
    "content_version": "1.0.0"
  }
}
```

The saved candidate contains the canonical manifest, plot and provenance
companion. It records the actual used pens, roll width and printed `cut_labels`.
The draw pen writes the checked cut-plan line in the header above each piece.
Roll placement reserves space for the full header at its plotted text size,
including after material compensation. Cutting and
cut notches need channels distinct from drawing and drill marks. For example,
cut 7, draw 9 and notch 23 pass on a drawing without drill marks. A shared cut
and draw pen refuses production preflight. The emitted channels still need a
receiver check before the package is used on a physical plotter or cutter.

### Combining release artifacts

Put one request per target in an `artifacts` list to prepare them together.
Each request names its own saved Factory Profile and any required settings.
This example puts a true-scale PDF and named R12 DXF in one candidate.

```json
{
  "do": "prepare_release",
  "artifacts": [
    {
      "target": "pdf-a0",
      "layout": "a4_tiled",
      "factory_profile": {
        "path": "profiles/workroom/1.0.0.json",
        "profile_id": "workroom",
        "schema_version": "2.0",
        "content_version": "1.0.0"
      }
    },
    {
      "target": "dxf-aama-named",
      "factory_profile": {
        "path": "profiles/workroom-dxf/1.0.0.json",
        "profile_id": "workroom-dxf",
        "schema_version": "2.0",
        "content_version": "1.0.0"
      }
    }
  ]
}
```

Preparation checks each artifact and companion and saves the ordered settings
and profile decisions in one manifest. With multiple targets, each profile
assumption names the target that used it. An empty list or a repeated target
refuses preparation.
If a later target fails its checks, the entire request fails before staging.
Save persists every member with the manifest in one operation. A list with
one request gives the same candidate as that request on its own.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `stitchcad` | The program this chapter describes |
| `sc-cli` | The crate that holds it |
| `native-headless` | The runtime profile with no viewport, for the command line, agents and CI |
| `token` | An input's name, which the recipe reads |
| `um` | A length in whole micrometres |
| `at_most_um` | The largest value a `solve` step allows, in micrometres |
| `expect_revision` | The revision a `change` was made against, for the bus to check |
| `failed` | A diagnostic's stable code |
| `message` | A diagnostic's reason, in a sentence |
| `field` | The declaration identified by a diagnostic, when available |
| `step` | A step's position in the session, starting at 0 |
| `kind` | A binding's kind |
| `name` | A binding's name |
| `value` | A binding's value in the internal unit of its kind |
| `revision` | The Design's revision after a step |
| `reopen` | The step that rebuilds the Design from the saved project |
| `outline` | A `render` step's points |
| `zero` | A length of nothing, for an outline point on an axis |
| `path` | Where an `export` step puts the drawing in the project |
| `draft` | The step that draws the pieces |
| `export_pattern` | The step that writes the drafted pattern |
| `check_profile_release` | Check used named DXF, HPGL or PDF requirements under production policy against a saved pin |
| `preview_release_manifest` | Inspect the nine release fields for the checked file pair and current source scope |
| `prepare_release` | Check and stage one complete unapproved candidate from one or more distinct targets |
| `artifacts` | Ordered list of the requested target exports and their own settings |
| `manifest_path` | The project-relative path to the candidate's canonical manifest |
| `package_identity` | The digest algorithm and exact digest of the canonical manifest |
| `artifact_hashes` | Package-relative paths, SHA-256 digests and lengths of the checked output and companion |
| `declared_sizes` | The draft's size names and input overrides in their authored order |
| `artifact_sizes` | The size labels carried by the checked artifacts |
| `release_ease` | A revisioned ease set with body, garment POM and fit mappings |
| `mappings` | The authored list of body-to-garment ease mappings in the set |
| `garment_pom` | The evaluated recipe length for a named garment point of measure |
| `compression_provenance` | The source identity that explicitly declares negative ease |
| `release_materials` | The material reference declarations and piece assignments authored with the draft |
| `release_fasteners` | Fastener placement declarations authored with the draft |
| `release_notions` | Hardware quantities declared against the draft's closure placements |
| `centred_zipper` | A zipper placed along both sides of the same straight seam |
| `centre_back` | The closure name used in the reference skirt zipper example |
| `hook_and_bar` | One hook plus one bar, anchored to their drawn pieces |
| `band_closure` | The closure name used in the reference skirt waistband example |
| `material_id` | The ULID of a material declared in the same draft |
| `cutting_side` | The fabric side facing up for cutting |
| `wrong_side` | Cut with the fabric's wrong side facing up |
| `fold_edge` | The named fold boundary edge, or null for a flat cut |
| `fold_guides_um` | The endpoints of the prepared PDF's fold guide for each folded piece |
| `button_pairs_um` | Button centres and directed buttonhole endpoints in the prepared PDF's drawing coordinates |
| `zipper_openings_um` | Paired directed zipper openings in the prepared PDF's drawing coordinates |
| `hook_and_bar_um` | Paired hook and bar attachment positions and directions in the prepared PDF's drawing coordinates |
| `cut_labels` | The exact cut-plan line printed for each piece in the prepared PDF, named DXF or HPGL |
| `mirrored_pairs` | Cut half the declared quantity in each hand |
| `companion` | The other named piece of a separately drawn pair |
| `handedness` | Left or right for a paired piece |
| `prepare_profile_draft` | Evaluates and checks the session's drawing for a Factory Profile |
| `profile_dxf_draft` | Prepares and writes an unapproved named R12 draft from the selected Factory Profile |
| `profile_hpgl_draft` | Writes an unapproved HPGL draft with the selected profile's pens |
| `profile_pdf_preview` | Writes a true-scale PDF preview with pinned units, allowance, notches and material handling |
| `roll_width_um` | Usable plotter roll width in whole micrometres |
| `factory_candidate_fields` | The resolved scalar values and field policies used for the written candidate |
| `factory_profile` | Exact profile pin and source file for the draft |
| `notch_context` | Sample or production dimensions for bound notches in a pinned PDF, DXF or HPGL export |
| `production` | Selects production notch dimensions within the same unapproved preview |
| `preview_profile_share` | The replay step that shows the public subset of an exact saved edition |
| `prepare_profile_share` | The replay step that stages the exact preview for local review |
| `public_profile` | The canonical payload shown in a share preview |
| `sha256` | SHA-256 digest of the canonical public payload |
| `preview_sha256` | The expected digest copied from the contribution preview |
| `contributor` | The role that consents to release the previewed packet |
| `domain-expert` | The role judging whether the packet is suitable for the cutting room |
| `maintainer` | The role judging whether the packet can be published |
| `review_key` | The person's authorized signing key used by OpenSSH |
| `content_version` | The exact edition of a saved Factory Profile |
| `layers` | Optional sourced declarations for fields the pinned draft uses |
| `blocks_all` | A Factory Profile effect requiring resolution before any artifact that uses the field |
| `style` | The drafted style's name |
| `size` | The drafted size's name |
| `pieces` | A `draft` step's pieces |
| `quantity` | How many of a piece to cut |
| `start` | A boundary's first point |
| `edges` | A boundary's edges |
| `to` | Where an edge ends |
| `width` | An edge's seam allowance, by length name |
| `corner` | An edge's corner treatment, named in [the offsets chapter](offsets.md) |
| `first` | A Bézier edge's first control point |
| `second` | A Bézier edge's second control point |
| `grain` | A piece's grainline |
| `internal` | A piece's internal lines |
| `through` | A point an arc passes through |
| `notches` | A piece's notches |
| `labels` | A piece's labels |
| `at` | Where a label sits |
| `text` | A label's words |
| `mirror_of` | The earlier piece this one mirrors |
| `NOTCH_REACH` | How far a named notch may lie from the cut line: 100 micrometres |
| `canonical` | The canonical text form |
| `dxf` | The DXF target |
| `pdf` | A true-scale PDF |
| `semantics` | Which line a DXF puts on its cut layer |
| `cut_as_1` | The cut line is on the cut layer |
| `sew_as_1` | The net line is on the cut layer |
| `layout` | A PDF's sheets |
| `a0` | One A0 sheet |
| `a0_tiled` | A0 sheets, tiled |
| `a3_tiled` | A3 sheets, tiled |
| `a4_tiled` | A4 sheets, tiled |
| `format` | A session's format version, or an export's file format |
| `closures` | The step that reports what closing each closure does |
| `darts` | A piece's darts |
| `tucks` | A piece's tucks |
| `pleats` | A piece's pleats |
| `gathers` | A piece's gathers |
| `slash_spreads` | A piece's slash-and-spread operations |
| `near` | A dart's near leg's top |
| `far` | A dart's far leg's top |
| `apex` | A dart's apex |
| `intake` | What a closure declares it takes up |
| `from` | Where a closure's range starts |
| `from_end` | Where a tuck's first fold line ends |
| `to_end` | Where a tuck's second fold line ends |
| `gathered_to` | The length a gather draws its range up to |
| `pivot` | The point a slash and spread turns about |
| `slash_to` | Where the slash meets the boundary |
| `spread` | How far the slash opens there |
| `walk` | The step that walks each seam |
| `plant_balance_notch` | The step that plants a notch on both sides of a seam |
| `true_seam` | The step that makes a seam's sides match |
| `seams` | A draft's list of seams |
| `fits` | A draft's list of lengths to solve for |
| `pockets` | A draft's list of pockets |
| `buttons` | A draft's list of buttons and their holes |
| `sizes` | A draft's size set |
| `grading` | How a draft says it grades |
| `edit_edge` | The step that edits a named edge |
| `references` | The step that lists what holds an edge |
| `repair_reference` | The step that closes a repair task |
| `regenerate` | The step that draws every size |
| `grade` | The step that moves the sample by a table |
| `check_extremes` | The step that checks the two ends of the set |
| `export_graded` | The step that writes one grading mode |
