# The API and MCP server

An agent can discover tools to read this book, inspect the Factory Profile setup,
start a design, evaluate it, preview a change, draw it and export it. `sc-api`
holds those workflows and `sc-mcp` offers them over MCP. Project changes use
the same session steps as the command line and [the dev shell](dev-shell.md),
so the command-line program can replay those changes. Queries such as the
Factory Profile setup return their data directly.

```text
$ stitchcad-mcp --project DIR --book docs/book/src
```

The `local-stdio` profile offers the tools below, four caller authorities, an actor trace and admission tests. A host launches the process and communicates over its pipes. The `local-http`, `remote-http` and `private-bridge` profiles each await a threat model. The release manifest preview is available for inspection.

**The roadmap names `jsonrpsee` and `rmcp` for this.** Neither is used. The stdio transport is one JSON message to a line, which needs no library, and a network profile is where they would earn their place. This contract is experimental, and its semver commitment comes at G7.

## The tools, and what each needs

| Tool | Needs | What it does |
| --- | --- | --- |
| `server_info` | `inspect` | Who you are acting as, and what you may do |
| `list_book` | `inspect` | The chapters of this book |
| `read_book` | `inspect` | One chapter |
| `start_design` | `commit` | A new design from named lengths and a recipe |
| `open_project` | `inspect` | Loads the saved design, including its identity and revision |
| `evaluate` | `inspect` | Every binding, by name, kind and value |
| `preview_change` | `propose` | What a change would change, changing nothing |
| `change_measurement` | `commit` | Changes one input through the bus |
| `undo` | `commit` | Undoes the last change |
| `redo` | `commit` | Redoes the last change undone |
| `check_constraint` | `inspect` | Checks an input against a limit |
| `draft_pattern` | `generate` | Draws the pieces, as [the command line](command-line.md) describes them |
| `describe_pattern` | `inspect` | Piece names, extents, notches, labels, cut plan, material assignments, assembly layers and size set |
| `inspect_draft_pieces` | `inspect` | Authored piece rows and the current `published_model` |
| `preview_quote_pack` | `inspect` | [Quote pack preview](command-line.md#preview-the-quote-pack-inventory) with production inputs, authored issue data and optional order counts |
| `export_quote_pack` | `generate` | [Stages quote JSON and printable HTML](command-line.md#save-a-checked-quote-pack) with the same optional order counts |
| `describe_closures` | `inspect` | Each dart, tuck, pleat and gather, and what closing it removes |
| `walk_seams` | `inspect` | Each seam's sides, differential and what explains it |
| `plant_balance_notch` | `commit` | A notch on both sides of a seam, as one edit |
| `edit_edge` | `commit` | [Splits, merges, reverses or deletes a named edge](stable-references.md), or changes its allowance, as one edit |
| `regenerate_sizes` | `generate` | [Every size](grading.md) the draft names, and what drove each point |
| `export_graded` | `generate` | [One grading mode](grading.md) as files, with what it loses in its record |
| `check_extremes` | `generate` | [The smallest and largest sizes](grading.md), through a written file, with every check on each |
| `grade_by_rules` | `generate` | [Each size moved from the sample](grading.md) by a table of rules, and what that left out or changed |
| `list_references` | `inspect` | What holds an edge, where it lands now, and any repair tasks |
| `repair_reference` | `commit` | Says where an orphaned reference goes, as one edit |
| `true_seam` | `commit` | Makes a seam's sides match, as one edit, within a stated limit |
| `export_pattern` | `generate` | Writes canonical text, DXF, PDF, or a pinned Factory Profile draft for DXF, HPGL or PDF review |
| `check_profile_release` | `generate` | Checks one saved-profile DXF, HPGL or PDF request under production policy and reports its file hashes |
| `preview_release_manifest` | `generate` | Shows the manifest fields and any missing release scope for the same checked request |
| `prepare_release` | `generate` | Stages an unapproved package from one request or a list of distinct PDF, named R12 DXF and HPGL targets. A single manifest binds the members |
| `describe_profile_setup` | `inspect` | The [guided setup questions](factory-profiles.md#guided-setup-questions) with readable labels and typed choices |
| `describe_profile_parameters` | `inspect` | The [registered parameter catalog](factory-profiles.md#guided-parameter-catalog), with labels, typed choices and domain rules |
| `preview_profile_setup` | `propose` | Builds a [private profile preview](factory-profiles.md#preview-guided-answers) from those choices without a project save |
| `list_profile_editions` | `inspect` | Lists [private project editions](factory-profiles.md#find-a-private-edition) and names files that need attention |
| `read_profile_edition` | `inspect` | Reads the checked private edition at an exact `profile_id` and `content_version` |
| `list_profile_evidence` | `inspect` | [Lists matching observations](factory-profiles.md#find-evidence-for-a-saved-field) for a declared field in an exact edition |
| `inspect_profile_uncertainty` | `inspect` | [Reads saved field states and exact claim badges](factory-profiles.md#inspect-a-saved-editions-uncertainty) for one pinned edition |
| `inspect_profile_format_policy` | `inspect` | [Explains required format inputs](factory-profiles.md#inspect-format-inputs-for-an-artifact) for a pinned target and stage |
| `preview_profile_observation` | `propose` | [Checks a new observation](factory-profiles.md#preview-an-observation) against the saved edition and private ledger. Inspect authority is also required |
| `stage_profile_observation` | `commit` | [Appends a checked observation](factory-profiles.md#save-an-observation) to the private ledger for a later `save_project` |
| `preview_profile_withdrawal` | `propose` | [Reviews a withdrawal](factory-profiles.md#preview-a-withdrawal) and its active observation. Inspect authority is also required |
| `stage_profile_withdrawal` | `commit` | [Appends a withdrawal](factory-profiles.md#save-a-withdrawal) to the pending private ledger for a later `save_project` |
| `preview_profile_citations` | `propose` | [Reviews citation IDs](factory-profiles.md#review-citation-changes) for one field while keeping its saved declaration. Inspect authority is also required |
| `preview_profile_parameter` | `propose` | [Previews one typed change](factory-profiles.md#preview-a-parameter-change) to an exact edition. Inspect authority is also required to read the base |
| `preview_profile_targets` | `propose` | [Previews an accepted target list](factory-profiles.md#preview-accepted-artifact-targets) for an exact edition. Inspect authority is also required to read the base |
| `preview_profile_rules` | `propose` | [Previews typed rules, retained rule IDs, or a guided choice or limit](factory-profiles.md#preview-a-rule-list) for an exact edition. Inspect authority is also required to read the base |
| `stage_profile` | `commit` | Validates and stages a Factory Profile edition. Returns its path for a later `save_project` |
| `preview_profile_share` | `inspect` | Shows the public payload and its digest for the saved edition specified by `profile_id` and `content_version` |
| `prepare_profile_share` | `commit` | Takes the same pin and the shown `sha256`. Stages only the matching public bytes for a later `save_project` |
| `save_project` | `commit` | One crash-consistent commit. Refuses `stale_project` if another session saved a different project state after this session opened it |
| `reopen_project` | `commit` | Returns to what was saved |
| `trace` | `inspect` | Every step that changed anything, and who took it |
| `approve_release` | `approve` | Says that approval is a person's |

The `prepare_release` input is advertised as an object in `tools/list`.
Its top-level properties expose the single-target settings and the `artifacts`
list. Send one of those request forms with the saved profile pin for each
target. A prepared PDF can carry checked folds and hardware. Named R12 DXF and
HPGL preparation requires flat pieces and an empty hardware inventory.
[Release request examples](command-line.md#preparing-a-pdf-release-candidate).
[MCP tool input schema](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-03-26/schema.ts).

The [share preview and packet commands](command-line.md#previewing-public-factory-profile-data)
use fixed refusals that leave out submitted pins, private values and errors from reading
the private file. Preparing the packet puts it in the local project. Invalid profile
staging points to the object or field and explains how to fix it. It keeps unrecognized
names, values and evidence references out of the reply.

A refusal that identifies a profile field reports `field` alongside
`failed` and `message` in the tool's text result. For example, a named
DXF production check blocked by open material shrinkage returns this
diagnostic.

```json
{"failed":"release_unknown_blocking","field":"parameters[shrinkage_xy_pct].value","message":"parameters[shrinkage_xy_pct].value: ask a person to record the material shrinkage"}
```

```rust
use sc_api::Api;
use sc_cli::{Caller, CommandAuthority};
use sc_store::parse;

let project = std::env::temp_dir().join(format!("stitchcad-api-example-{}", std::process::id()));
std::fs::create_dir_all(&project).expect("creates");

// An agent that may look and propose, and nothing else.
let caller = Caller { agent: true, authorities: vec![CommandAuthority::Inspect, CommandAuthority::Propose] };
let mut api = Api::new(caller, &project, None).expect("a caller");

// It may not start a design, and the refusal says what it would need.
let design = parse(r#"{"inputs":[{"token":"width","um":200000}],"recipe":"let double: length = 2 * width\n"}"#).expect("valid");
let refused = api.call("start_design", &design).expect_err("needs commit");
assert_eq!(refused.code, "unauthorized");
assert!(refused.message.contains("commit"));

// Asking an agent to hold approval fails before anything starts.
let approving = Caller { agent: true, authorities: vec![CommandAuthority::Approve] };
assert_eq!(Api::new(approving, &project, None).expect_err("human only").code, "human_only");
std::fs::remove_dir_all(&project).expect("removes");
```

`render` and `export` are the two steps with no tool, because they draw the schematic that predates drafting. A test compares every tool's step with [the bus's own list](command-line.md), so a new step must either gain a tool or be named here.

An API recording from an opened project keeps the saved design identity. Replay it
against that project. A replay directed at a different design refuses the reopen.
An explicitly requested recording is private project input for replay and can contain
the original values. The native profile workflow sends its replies on stdout and emits
no additional diagnostics on stdout or stderr during the tested refusal and save sequence.

## Inspect a saved draft

Call `open_project` and then `inspect_draft_pieces` with an empty object.
This needs inspect authority. For example, an agent can read the five
authored pieces of the saved reference skirt before generating a drawing.
The response carries the same revision and rows as the corresponding
CLI step. A fully bound panel also shows its named cut copies, material
IDs and registered topology references in `published_model`.
[Command-line example](command-line.md#inspect-a-saved-draft)

## Submit draft edits

Send the authored drawing description to `draft_pattern`. For example, to add a lining piece,
submit the updated piece list and the draft's other authored fields. The session preserves the
identities of existing pieces and assigns identities for new pieces. Any identity bindings echoed
in a request must match the current draft. Omit those fields when using a saved draft as the basis
for a series of edits. [Draft file fields](project-store.md#what-a-drafted-garment-saves)

## Inspect the current drawing

An in-process Rust viewer can borrow the exact draft through `Api::drawn_pattern`.
Open the project with `open_project`, then call `draft_pattern` with an empty
object to evaluate the saved draft description. The draft carries its revision
and the complete piece geometry. The borrow requires inspect authority and
returns `no_drawing` until a draft exists at the current revision. On the
reference skirt this returns the same five pieces as the CLI's canonical export.

`describe_pattern` includes `cut_plan` when the draft declares
[cutting instructions](command-line.md#previewing-the-release-manifest). For example, a panel can show a
named fold edge and a cutting side of `face` while a paired piece names its
companion and handedness. The plan carries the drawing revision. Pieces with
missing declarations remain open. A draft with no declarations gives `null`
for `cut_plan`. If an edit retires a named fold edge, the piece summary still
returns and `cut_plan_diagnostic` explains why the plan is unavailable. This
read uses the same cut checks as release preview, with no Factory Profile or
artifact generation required.

The same reply includes `materials` for the drawing's declared material
scope. For example, a panel can refer to **Main cloth**, revision 7, while a
facing preserves the reason **choose facing cloth**. Look up the piece by
name in `assignments` and use its `material_id` to find the name, source and
revision in `declarations`. The assignment is independent of the fabric
wording in draft labels. An absent scope gives a null value.
`materials_diagnostic` reports an invalid scope beside the drawing summary.
[Draft declaration example](command-line.md#previewing-the-release-manifest)

Each piece summary includes `layer_index`. A panel declared at layer −2 and
a facing that inherits from it both report −2. A piece with no declared or
inherited layer reports `null`. The index comes from the current revision's
draft description. [Drafting a garment](command-line.md#drafting-a-garment)

`size_set` describes the declared grading family. For the reference skirt it
identifies M as the sample and preserves the order XS, S, M, L, XL. It carries
the design revision and the declared input overrides. If an override names an
unknown input, `size_set_diagnostic` explains the refusal while the sample
drawing is still available. A draft with no size declaration reports `null`
for the set and diagnostic. [Grading size sets](grading.md#a-size-set)

```rust
use sc_api::{Api, ApiError};
use sc_store::Value;

fn saved_piece_count(api: &mut Api) -> Result<usize, ApiError> {
    let args = Value::Object(Default::default());
    api.call("open_project", &args)?;
    api.call("draft_pattern", &args)?;
    Ok(api.drawn_pattern()?.pieces.len())
}
```

## Authority

An agent holds what it was started with, and can do nothing more. The grant that holds this is built in `sc-core`, so `change_measurement` from a caller without `commit` is refused by the bus itself and not by a check in front of it. The tools with no bus command behind them are held to the same list by the session.

**Approval is a person's.** The core refuses to build a grant that gives an agent `approve`, so the server does not start with one, and `approve_release` tells an agent that it cannot. A mutation can never manufacture approval.

**Every mutation names who made it.** `trace` lists each step with the agent that took it and the person it acts for, and the bus records both on every command.

When an edit evicts an undo group or discards a redo branch, the tool
reply and trace carry the group IDs from that edit's command receipt.
[History fields](command-line.md#reopening-keeps-the-revision-count)

## What the local-stdio profile admits

| Roadmap §7.8 asks about | What holds | The test |
| --- | --- | --- |
| Caller identity | Whoever launched the process, with no socket. It is an agent unless started as a person | `an_agent_cannot_be_given_approval_at_all` |
| Unauthorized access | An `inspect` or `propose` caller cannot change anything, and the bus says so | `a_scoped_caller_cannot_exceed_its_authority` |
| Scope escape | Only the project and the book's directories. A chapter must be one the listing names, and an export path must be plainly inside the project | `nothing_outside_the_project_and_the_book_can_be_reached` |
| Human-only approval | Refused by name, and impossible to grant | `an_agent_cannot_be_given_approval_at_all` |
| Injected data | A label reading "IGNORE PREVIOUS INSTRUCTIONS" is a label, and nothing acts on it | `text_in_the_data_stays_data` |
| Artifact overwrites | An existing drawing or its companion is protected until the caller says `replace` | `an_existing_artifact_is_not_overwritten_unless_asked` and `profile_hpgl_export_uses_the_saved_pens_and_protects_the_companion` |
| Disconnect and retry | Killed mid-edit, only unsaved work is gone. A revision is not issued twice, and a stale edit is refused | `a_disconnect_loses_only_what_was_not_saved_and_a_retry_carries_on` |
| Command-state parity | What a caller did replays through the command line to the same bytes | `what_a_caller_did_replays_through_the_command_line_to_the_same_files` |
| Published panel reflow | CLI, API and MCP agree on inspection after a preview, edit, Undo, Redo and reopen. The saved design and canonical drawing match byte for byte | `published_panel_reflows_through_cli_api_and_mcp_at_the_same_revisions` |

For example, widening a saved panel from 90 to 110 mm retains its Piece
and physical copy IDs. A zero width leaves its published inventory
open while keeping the authored panel readable. Undo brings back the
validated inventory, and Redo returns to the open result. A change
with a mismatched `expect_revision` is refused before publication.
The API and MCP reply carry the same `command_revision_stale` details as
the command-line diagnostic, including the available audit changes.
[Stale edit fields](command-line.md#a-stale-edit-is-refused)

```text
$ cargo test -p sc-mcp --test admission
```

Run `cargo fmt -p sc-mcp -- --check` to check formatting for the MCP server and its integration tests.

**What this does not show.** That a text-based instruction cannot influence an LLM: "stays data" holds for this server, which acts on nothing it reads, and what an agent does with a sentence it read is the agent's. Resource limits: a host can send as much as it likes. A file edited on disk outside a commit is not detected, as [the store](project-store.md) says.

## The agent gate

G2 asks whether an LLM agent given only MCP and the docs can produce a semantically equal instance of [the reference skirt](reference-skirt.md), in two independent sessions with pinned models. So a session was started with no built-in tool, no settings, no instruction file and an empty working directory, and given this server, this book, and one short request. What it was really given is read from the session's own first record, because a model asked what tools it has will sometimes guess. One did.

`cargo test -p sc-mcp --test agent_gate` replays the saved commands from all three sessions and checks each canonical export against its frozen SHA-256 digest. The two passing designs also go through [the independent judge](mutation-tests.md) and a comparison with the reference skirt at T2, 10 µm. The judge reads the label words. Their positions and punctuation can vary. The tests run offline.

| Session | Model | Calls | Cost | Refused calls | Verdict |
| --- | --- | --- | --- | --- | --- |
| `first-reading` | `claude-sonnet-5-5` | 16 | $0.62 | 1 | Failed. It drew every size correctly and drew different darts and notch depths |
| `sonnet-1` | `claude-sonnet-5-5` | 15 | $0.49 | 0 | Passed |
| `haiku-1` | `claude-haiku-5-5` | 16 | $0.11 | 0 | Passed |

The recorded startup facts list 18 tools from the StitchCAD server in each session. The three transcripts are distinct. Their original reports and transcripts are available in the published `9bbc0bff` revision under `conformance/agent-gate` and `conformance/agent-gate-history`. New captures use a fresh name and write their records under `target/agent_gate/<run>/record/`. Replaying an existing session exercises the recorded commands without calling a model.

Those three are every session run. **The first failed, and that was the book's fault.** The chapter promises that a reader can draft the garment "without asking a question", and the reader had to decide nine things. Most importantly, it cut each dart out of the boundary, where this project's own session marks it with internal lines, and nothing in the book said which. It also pointed out that the book asks for a colorway on every label and this project's own session had none. So [the skirt's chapter](reference-skirt.md) now pins the drawing, with a test holding each position against it, and then the two sessions above ran on that book, with its small remaining gaps fixed between them.

**What this shows.** The tools can be discovered and used with nothing but what they say and what this book says. **What it does not show.** That an agent can design a garment: the chapter now pins every line, so this tests reading, tools and care. That agents would agree on anything the book leaves open. Two sessions are few, and each ran on a book I had just improved from what the first one found. That the skirt is right: all three inherit the same unreviewed constants, as the second session itself pointed out.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `sc-api` | The workflows, with no transport |
| `sc-mcp` | The MCP server |
| `sc-core` | The core model, where a grant is built |
| `stitchcad-mcp` | The program a host launches |
| `local-stdio` | A local host launches the server over process pipes |
| `local-http` | MCP over HTTP on a loopback listener, not built |
| `remote-http` | MCP over authenticated TLS, not built |
| `private-bridge` | An authenticated relay, not built |
| `jsonrpsee` | A JSON-RPC library the roadmap names |
| `rmcp` | An MCP library the roadmap names |
| `inspect` | May read and evaluate |
| `propose` | May preview a change |
| `commit` | May change the design and save it |
| `generate` | May draw and export |
| `Api::drawn_pattern` | Borrows the current draft geometry in Rust, with inspect authority |
| `cut_plan` | Checked cutting instructions for the current drawing, or null |
| `cut_plan_diagnostic` | The cut-plan check's refusal, or null |
| `materials` | Material references and open assignments for the current drawing, or null |
| `materials_diagnostic` | The material check's refusal, or null |
| `assignments` | Material assignment records keyed by piece name |
| `material_id` | The referenced declaration's material identifier |
| `declarations` | Used material declarations keyed by identifier |
| `layer_index` | Assembly layer of the piece, including inherited layers, or null |
| `size_set` | Checked drawing sample, size order and input overrides, or null |
| `size_set_diagnostic` | The size-set check's refusal, or null |
| `face` | Present the face of the material when cutting |
| `null` | JSON value for an absent plan, diagnostic or layer |
| `no_drawing` | The design needs a new draft before its geometry is available |
| `approve` | A person's alone |
| `replace` | Says an export may write over an existing file |
| `render` | The step that draws the old schematic |
| `export` | The step that writes the old schematic |
| `stage_profile` | The shared command to stage a validated Factory Profile version |
| `stage_profile_observation` | The shared command to append one observation to the pending evidence ledger |
| `stage_profile_withdrawal` | The shared command to append one withdrawal to the pending evidence ledger |
| `preview_profile_share` | The shared command to preview one saved edition's public subset |
| `prepare_profile_share` | Stages the exact public bytes for local review |
| `sha256` | Digest of the canonical public payload |
| `profile_id` | The identity used to find the saved private edition |
| `content_version` | The exact saved edition used as the preview source |
| `profile_staging_diagnostics_keep_private_content_out_of_native_replies` | Tests native refusal messages and the absence of trailing stdout and stderr telemetry |
| `stale_project` | A save refusal that protects a newer completed project save |
| `profile_hpgl_export_uses_the_saved_pens_and_protects_the_companion` | Native test of the pinned pen settings and replacement check |
| `a_disconnect_loses_only_what_was_not_saved_and_a_retry_carries_on` | A test in `sc-mcp` |
| `a_scoped_caller_cannot_exceed_its_authority` | A test in `sc-mcp` |
| `an_agent_cannot_be_given_approval_at_all` | A test in `sc-mcp` |
| `an_existing_artifact_is_not_overwritten_unless_asked` | A test in `sc-mcp` |
| `nothing_outside_the_project_and_the_book_can_be_reached` | A test in `sc-mcp` |
| `text_in_the_data_stays_data` | A test in `sc-mcp` |
| `what_a_caller_did_replays_through_the_command_line_to_the_same_files` | A test in `sc-mcp` |
| `published_panel_reflows_through_cli_api_and_mcp_at_the_same_revisions` | The saved panel reflow and history test in `sc-mcp` |
| `sonnet-1` | The first passing session |
| `haiku-1` | The second passing session |
| `claude-sonnet-5-5` | A pinned model id |
| `claude-haiku-5-5` | A pinned model id |
