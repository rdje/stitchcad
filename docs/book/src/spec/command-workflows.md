# Builtin command workflows and native evidence

The immutable core registry declares three current workflows once, through CommandWorkflowId and
CommandWorkflowStep. Commands, classes and complete purpose-permission sets are projected from those
stages and the actual command catalog. Mutation-group permission metadata uses the same purpose rule
as actual core authorization. Discovery reads no model, session, grant, policy or remaining quota.

## Generated registry

The following view comes from the native example and is checked against the public registry.
It describes core operation sequences. The adapter report below adds the workflow tests
and resulting Design digests.

<!-- native-workflows -->

Regenerate the view with:

```bash
python3 -I -B scripts/local_environment.py -- cargo run -p sc-core --example command_workflows
```

The example writes Markdown to stdout and changes no project data. Core conformance checks refuse
missing, reordered or stale rows. Workflow identities are stable discovery tokens; stage tokens are
operations over existing commands, including history requests, rather than new command identities.
Schema-only commands require their own runtime handlers.

## Adapter coverage

The coverage report uses the same registry order and authority requirements.
It lists API and MCP saved Piece inspection with the test that compares their
reports and checks the project files. A read leaves the same reference
Design digest in both adapters. The report names the task that owns each
missing workflow. Complete UI coverage and the atomic material,
measurement and notch workflow remain open.

<!-- adapter-workflow-coverage -->

Publication runs both examples from the locked workspace and fills the
tables in its private copy of the book sources. The coverage example
also prints the adapter table on its own.

```bash
python3 -I -B scripts/local_environment.py -- \
  cargo run --locked --offline -p sc-cli --example workflow_coverage
```

The command writes the Markdown table to stdout. The inspection evidence is
the MCP admission test for two inspection-only callers opening the same
saved draft before drawing. [API and MCP admission](api-and-mcp.md#what-the-local-stdio-profile-admits)

## Reading the metadata

```rust
use sc_core::command::{CommandAuthority, CommandWorkflowId};

let workflow = CommandWorkflowId::EditMetadata;
assert_eq!(workflow.token(), "edit_metadata");
assert_eq!(workflow.required_authorities(),
           vec![CommandAuthority::Inspect, CommandAuthority::Commit]);
for stage in workflow.steps() {
    let commands = stage.commands();
    let exact_permission = stage.required_authority();
    // Adapters still route actual arguments through freshly authorized bus operations.
}
```

Exact from_token lookup accepts only the published spelling, without whitespace/case aliases or a default.
The inspection workflow needs only Inspect. Its actual query requires no edit capacity or installed
mutation policies. The edit workflow reads Pieces, previews the original three-member metadata group,
commits it once, retrieves its exact accepted replay, then reads the resulting Pieces. The group
contains AssignMaterial, ChangeMeasurement and AddNotch, in that order. The history workflow reads,
commits that same kind of group, reads, Undoes and reads, then Redoes and reads. Undo/Redo retain the
original group's command scope rather than inventing new catalog commands.

Every actual group operation retains its own complete live grant/scope and current revision checks.
Permissions are independent: Commit does not include Inspect, and Inspect does not include Commit.
The registry reports the complete set needed across stages; it neither combines incomplete grants
nor supplies an authenticated decision. Distinct workflow stages are separate operations. Atomicity
belongs to each metadata group or history action, not to the whole multi-operation workflow.

## Native acceptance and remaining scope

The reference skirt's authorized `GetPieceList` query returns five typed
authored rows. These carry assigned identities, names, exact quantities and
mirror sources. A reopened legacy draft supplies the rows with open identities.
Draft replacement can assign the skirt front two copies cut wrong side up in
a mirrored pair and explicitly leave the back fabric unresolved. Undo restores
the prior quantities and declarations. Redo and reopen recover the pair and
the exact unresolved reason. When a declaration is malformed, the typed row
records that state and the saved-draft report retains the original source.
The native session publishes the validated structural Piece inventory when
the boundary, physical copies and material declarations resolve. A measurement
edit reconstructs the model at its new revision. History restores the model
at the selected revision. D524 owns the cross-adapter metadata proof.
[Parity table contract](command-layer.md#8-workflow-parity-and-the-table-that-proves-it)

When a typed AssignMaterial command changes a published Piece, the
session joins its current assignment to the saved draft by Piece ID.
For example, replacing Main cloth on a panel with the unresolved intent
“Choose lining” updates the draft report and drawing inspection.
Undo restores Main cloth, Redo restores the reason, and save and reopen
preserve the chosen revision's assignment. The intent remains in the
authored draft if a measurement makes the derived inventory open.

The draft source now comes from the same authorized `GetPieceList` result
as the structural inventory and represented revision. The saved-draft read
uses that source through the CLI, API and MCP.

Drawing and assembly layer inspection use the same authored piece names
and mirror sources. For example, a mirrored back piece with no layer of
its own inherits the source back's layer. The session can also return
those names, quantities and mirror sources after reopening, before
drawing. This read follows the authored description and preserves open
cut and material declarations. The saved source holds a piece ID and its
original boundary declaration. Drawing uses the declaration when creating
edge references, and a mirror uses its source's declaration and edit IDs.
Re-evaluating the recipe can change the lengths used by a merge while its
operation identity stays fixed. The references report joins the bound source
ledgers for one drawn revision and shows the merge lengths for that revision.
Its piece rows now follow each drawn boundary and identify a valid fold from
the same edge table. For example, deleting the named fold leaves a drawable
piece with an open fold reference and a release diagnostic. A new
slash-and-spread opening has a saved edge ID across input edits and reopen.
When the opening interrupts an edge, its adjoining runs have distinct
IDs. In the spread fixture, six boundary edges pass structural validation.
A grade point at the slash reports both candidates. The folded panel
and mirrored pair fixture also passes the core Piece and
PieceInventory constructors, with the original piece IDs and explicit
layer, cutting and material declarations. The reference report carries the
structural result for the represented revision. The reference inspection composes one
actual Design input model from the current input context, Pieces, physical
copies, ledger and materials. The folded panel and pair give 24 registered
endpoints on that candidate. The fixture's declared physical copies pass
CutPlan validation and keep their identities through a reorder, history
and reopen. The report preserves authored and reflected orientations.
Assigned and spare materials both retain their exact declared identities
and source editions. The catalog validates their canonical property
declarations with outstanding observations for the absent properties.
[Inspect a saved draft](command-line.md#inspect-a-saved-draft)

The actual native acceptance follows every registered stage through CommandBus using complete real
DesignSources, canonical inputs and the supported garment fixture. It checks the declared metadata
group, exact preview/publication, identity issuance, accepted replay, current Piece reads and complete
snapshot Undo/Redo. A separate grant check verifies that missing Inspect or Commit remains a real
refusal, matching the independently required permission set.

The core registry/book projection is checked by command_workflow_contract. Actual runtime evidence
lives in command_bus::workflow_registry inside sc-measure's design_inputs_contract target. These
checks certify the named native paths. [Combined native acceptance](#combined-native-acceptance)
now covers the current metadata bus/public contracts; full publication probes also pass45 cases. They grant no adapter availability or parity, persistent recovery, recipe
reevaluation, geometry, physical/profile realization, allocator/time or release certificate.

Library discovery itself does not install the three required policies, provide finite journal/history
capacity, refill identity reserves, authenticate a session, select a complete grant or guarantee that
a particular request will pass. Those prerequisites and all fresh failures remain at the actual bus.

## Combined native acceptance

After implemented metadata features and the workflow registry are complete, the current selected
native suites pass317 cases across21 test targets:

| Current selected contract population | Passed cases |
| --- | --- |
| core command data, scopes, authority and workflow:17 command_* targets | 66 |
| core model-resource contract | 47 |
| core metadata contract | 8 |
| complete Design-input contract, including98 actual command-bus cases | 163 |
| complete higher-source resource contract | 33 |

Command-namespace15 and Design-namespace34 doctests also pass:49 cases, including private-mutator,
borrow lifetime and sealed-accounting controls. These totals are derived from the completed native
outputs. The Design-input run includes the cache-growth repair, exact current/prospective resource
checks, mixed all-checkpoint cancellation, discarded-preparation diagnostics and registry-driven
execution of all three current workflows. Individual numbers are test populations, not additional
handlers or a broader product capability count.

The selected core targets are every immediate command_*.rs test file plus design_resource_contract
and design_metadata_contract; the source package runs design_inputs_contract and resource_contract.
Privacy/lifetime coverage uses cargo test -p sc-core --doc command:: and --doc design::. The project
local-environment launcher remains mandatory for these producers.

This accepts the current implemented native metadata bus and its declared public inputs. Remaining
mutation/evaluation/artifact/release handlers, adapter parity, persistence/reopen and browser execution
retain their actual roadmap owners. Full publication fixture probes pass45 cases, and complete
workspace CI still precedes an authorized push. No physical or release certificate follows here.

## Publication fixture acceptance

The complete existing publication suite passes45 probes. It checks the real book, copied-fixture
chapter/index/link/status/API refusals, original formula/statement currency guards, and actual
compiled guard-removal assertions. Named publication results remain compatible with copied-fixture
positive comparisons. A real unclosed generic triggers the builder-warning refusal; quoting it
restores the expected rendering. This is scoped publication integrity, not a prose/sewing or product
correctness certificate.

```bash
python3 -I -B scripts/local_environment.py -- bash docs/tasks/artifacts/book_publication/run_book_publication_probes.sh
```

Together with combined native317/doctests49, this closes current metadata acceptance. Adapter parity,
other runtime handlers, persistence/browser, full workspace CI and physical/release evidence remain
with their existing owners. G1 as a whole remains in progress.
