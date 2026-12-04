# Factory profiles

A factory's cutter takes centimetres or millimetres, wants the allowance in the outline or not, and reads one DXF version and not another. Get any of those wrong and the pattern looks fine until it is cut. A Factory Profile is where those facts live, with what is known about each one, including that nobody knows yet.

The profile reader validates parameters and typed rules, reports errors at their fields, and writes
the file in one canonical form. Changes to parameters or rules require a higher content version.
Rule templates render readable factory field labels and current values. The finite-domain solver
uses the recorded scalar parameters and applicable rules. The project evidence ledger records
observations and withdrawals, and the profile reader can check citations against it.
The field composer resolves compatible layer declarations and reports their sources. Named DXF
session exports apply layers to format, cutting settings, material shrinkage, emitted notch
geometry and active rule fields.

The [session command](command-line.md#saving-a-factory-profile-from-a-session) and
[API tool](api-and-mcp.md#the-tools-and-what-each-needs) stage validated private
project editions at their versioned paths. A normal project save persists the new
edition and preserves prior editions.

The [guided interview](command-line.md#guided-factory-profile-interview) records the
receiver's setup without requiring a profile file or a constraint expression. A
confirmed answer becomes a typed, named-draft requirement with a readable explanation.
For example, choosing millimetres generates an equality on the drawing units field.
Choosing **I don’t know yet** leaves that field open, with no default or requirement
invented. The interview records what the operator says and does not create receiving
evidence. Observations from a receiver belong in the evidence ledger.

```rust
use sc_profiles::{Profile, State};
use sc_store::parse;
use std::collections::BTreeSet;

let file = parse(r#"{
  "profile_id": "acme-cmt-pt",
  "schema_version": "2.0",
  "content_version": "1.3.0",
  "system": {"vendor": "lectra", "product": "modaris", "version_range": ["13.x"]},
  "accepts": ["dxf-aama-named", "plt"],
  "parameters": [
    {"name": "seam_allowance_policy", "type": "enum", "domain": ["included", "excluded"],
     "value": "included", "state": "known", "evidence": ["ev:2026-07-14"]},
    {"name": "units", "type": "enum", "domain": ["mm", "cm"], "state": "unknown",
     "default": "cm", "resolve": "ask_human", "artifact_effect": "blocks_release"},
    {"name": "max_cutting_width_mm", "type": "f32", "value": "1520.5", "state": "known"}
  ],
  "constraints_ast": [],
  "composition": {"precedence": ["hard_restriction", "factory_override", "preference", "default"]}
}"#).expect("the text is well formed");

let evidence = BTreeSet::from(["ev:2026-07-14".to_owned()]);
let profile = Profile::read(&file, &evidence).expect("it validates");

// The target system's versions mean something definite.
assert!(profile.system.admits("13.2.1"));
assert!(!profile.system.admits("14.0"));

// Nobody has told us the units. The default is there to offer a person, and it is not the value.
let units = &profile.parameters[1];
assert_eq!(units.state, State::Unknown);
assert_eq!(units.value, None);

// It says it is known and cites nothing. That is allowed, and it is listed rather than hidden.
assert_eq!(profile.known_without_evidence(), ["max_cutting_width_mm"]);
```

## Guided setup questions

The `describe_profile_setup` API and MCP tool returns the same four
factory questions as the terminal interview. A caller with Inspect
authority can read the form before opening a saved project. The tool
scopes the setup to a single-size named-layer DXF draft.

The result also gives labels and entry hints for the identity and receiver
fields. Each question has a stable field name, a readable label and prompt,
and choices with typed values. For example, the drawing units offer
Millimetres (`"mm"`) and Centimetres (`"cm"`). The question about the cut
layer returns `false` for the cut boundary and `true` for the sew boundary.
**I don’t know yet** has the value `null` on all four questions. It leaves
the field open when recorded in the interview.

Reading the setup does not inspect any saved Factory Profile or write any
project files. [API tool list](api-and-mcp.md#the-tools-and-what-each-needs)

## Guided parameter catalog

Call `describe_profile_parameters` with `{}` to discover the fields
available to a guided Factory Profile editor. Inspect authority suffices,
even before opening a project. The tool reads the same registry as the
profile validator and returns a label, a prompt and the stored value type
for each registered parameter.

For example, drawing units offer the text values `"mm"` and `"cm"`.
The cut layer offers Boolean `false` for the cut boundary and `true`
for the sew boundary. The cutting width takes an exact positive number
in millimetres. An open answer uses the unknown state when editing a
profile. The catalog choices represent concrete values.

| Name | Meaning |
| --- | --- |
| `kind` | Stored value type, including a Boolean, enumeration, exact number, pair, notch or pen map |
| `permits_domain` | A profile may restrict the parameter to a list of supported values |
| `requires_domain` | The profile must declare its allowed values |
| `positive` | When true, the numeric value must be above zero |
| `notch_shapes` | Registered notch choices with display labels |
| `pen_functions` | Registered plotter functions with display labels |
| `artifact_targets` | Registered accepted artifact targets with display labels |

## Preview guided answers

In the browser, choose **Factory Profile** in a saved project and use
**Preview profile** to review named DXF requirements and open answers.
Choose **Save reviewed edition** to add it to the project image.
[Browser example](browser-capabilities.md#preview-a-factory-profile)

The desktop **Factory Profile** panel previews the same answers and saves
reviewed editions in the open project folder.
[Desktop example](native-desktop.md#preview-a-factory-profile)

Give `preview_profile_setup` the proposed edition, receiving software
and all four answers. For example, this describes a millimetre Release 12
drawing with the cut boundary on its cut layer and an open allowance policy.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "vendor": "Example",
  "product": "CAD",
  "receiver_version": "13.x",
  "answers": {
    "units": "mm",
    "dxf_version_target": "r12",
    "cut_sew_swap": false,
    "seam_allowance_policy": null
  }
}
```

The tool returns the private `profile` object for review. The three
selected answers become typed parameters and requirements for the named
DXF draft. The allowance remains unknown with **Ask a person** and
**Blocks release** for its artifact effect. An absent answer or a value
outside the choices produces a diagnostic naming its field.

The preview takes Propose authority and writes no project files. To keep
the edition, use `stage_profile` and `save_project` with Commit authority.
Observations and release checks belong to their usual project workflows.
[API tool list](api-and-mcp.md#the-tools-and-what-each-needs)

## Find a private edition

After opening a project, call `list_profile_editions` with `{}`. Its
`editions` list names each checked profile, schema version, content
version and project-relative path. Editions are ordered by profile
name and then by numeric version. The list includes editions staged
in the active session before a save.

To inspect an exact edition, call `read_profile_edition` with
`{"profile_id":"cutting-room","content_version":"1.0.0"}`. The
returned `profile` contains its private field values, rules and
evidence references. Both tools require Inspect authority and leave
the project and its session trace intact. Their view is the open
project session. Reopen after another session saves new editions.

If one edition is unreadable or its identity disagrees with its path,
the list reports the file and reason in `diagnostics` and keeps the
other checked editions available. Reading the affected edition by pin
returns the refusal. [API tool list](api-and-mcp.md#the-tools-and-what-each-needs)

The [browser](browser-capabilities.md#view-a-saved-edition) and
[desktop](native-desktop.md#view-a-saved-edition) show these choices and
diagnostics in **Saved editions**.

## Preview a parameter change

Open the project and call `preview_profile_parameter` with Inspect and
Propose authority. Give the exact base edition, the intended next
content version and one complete parameter declaration. This example
changes the drawing units in `cutting-room` from millimetres to centimetres.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "next_content_version": "1.1.0",
  "parameter": {
    "name": "units",
    "type": "enum",
    "state": "known",
    "domain": ["mm", "cm"],
    "value": "cm"
  }
}
```

The result includes the candidate `profile`, its project `path` and
`constraint_checks`. The discrete constraint checks describe each
artifact target. A matching rule generated by the guided interview
follows the new known answer. Returning that answer to unknown removes
its generated requirement. Authored rules stay in the edition and their
conflicts appear in the constraint checks.

The preview validates the parameter, evidence references and edition
order. It leaves project files and the session trace intact. Once you
review the candidate, use `stage_profile` and `save_project` with Commit
authority to keep it. [API tool list](api-and-mcp.md#the-tools-and-what-each-needs)

The browser uses the same checks to
[preview a change to a saved parameter](browser-capabilities.md#preview-a-change-to-a-saved-parameter)
and [save the exact reviewed edition](browser-capabilities.md#save-the-reviewed-change).
The desktop app also [previews changes to a saved field](native-desktop.md#preview-a-change-to-a-saved-parameter)
and [saves the reviewed edition](native-desktop.md#save-the-reviewed-change) to the project folder.
Both can add scalar fields through [the browser editor](browser-capabilities.md#add-a-parameter)
or [the desktop editor](native-desktop.md#add-a-parameter).

## Preview accepted artifact targets

Open the project and call `preview_profile_targets` with Inspect and
Propose authority. Give the exact base edition, the intended next
content version and the complete `accepts` list. For example, add an
HPGL target to a named-layer DXF profile.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "next_content_version": "1.1.0",
  "accepts": ["dxf-aama-named", "plt"]
}
```

The candidate retains the same receiver, parameters, rules and evidence
references. Each target must be registered and listed once. If a
rule names a target you remove, the preview reports that rule's scope so
you can revise it first. The response includes the proposed profile, its
project path and a discrete constraint check per accepted target. An
empty list checks profile-wide rules.

The preview preserves the saved editions and trace. With Commit
authority, call `stage_profile` with the reviewed profile and
`save_project` to keep that exact edition.
[API tool list](api-and-mcp.md#the-tools-and-what-each-needs) ·
[browser accepted-target editor](browser-capabilities.md#edit-accepted-targets) ·
[desktop accepted-target editor](native-desktop.md#edit-accepted-targets)

## Public share preview

The [share preview](command-line.md#previewing-public-factory-profile-data) derives a
separate object from an exact saved private edition. It contains registered artifact
targets and known values for units, DXF version, spline policy, piece blocks and cut/sew
line mapping. For example, known millimetres appear as `"units":"mm"`. An open DXF
version and its offered default are omitted.

The preview omits the private name, receiver identity, edition, cutting and material
values, rules, evidence and free text. Its SHA-256 digest covers the canonical public
payload. A separate command takes that digest and prepares exactly those bytes for local
review. The [governance policy](../governance.md#5-what-is-public-and-what-never-is)
requires explicit share approval and review before publication.

The [review command](command-line.md#checking-a-packet-for-review) takes a copy of the
packet and the expected digest, with no private project involved. It requires the
canonical encoding, the registry order for targets and only the permitted public fields.

### Contribution decisions

The public profile library derives one canonical approval statement per role. For
example, the contributor's statement names the action `consent-to-share`, the role
`contributor` and the packet's exact SHA-256. The domain expert and maintainer each
approve for publication under their own role. Each statement changes when the packet
digest changes. The [statement command](command-line.md#preparing-a-statement-for-signature)
prints those exact bytes after verifying the packet.

An application supplies the trusted verifier, which authenticates the signer of each
exact statement and checks the person's current role. The library requires three human
decisions and different people for the domain and maintainer seats. It reports the
missing role when a decision is unavailable. The [native approval command](command-line.md#checking-approvals-for-publication)
checks detached OpenSSH signatures against the operator's trusted signers and yields
only the approved canonical public bytes.

The [review handoff command](command-line.md#authorizing-the-packet-for-review) takes
the exact same packet and verifies contributor consent before it yields the bytes for
review. The expert and maintainer can then inspect that public file and approve it.

## A mistake names its field

Every mistake is reported at once, in the order of the file, with a stable code. A person
fixing a file sees the whole list, and an editor can point at each field. Diagnostics use
schema names, item positions and instructions for correcting the input. For example, an
unrecognized target at `accepts[0]` is reported with the valid targets. An unknown key
is reported at its containing object. Invalid observation links use the evidence list
position, and artifact paths in evidence use their index in sorted key order.

```rust
use sc_profiles::Profile;
use sc_store::parse;
use std::collections::BTreeSet;

let file = parse(r#"{
  "profile_id": "acme-cmt-pt", "schema_version": "2.0", "content_version": "1.3.0",
  "system": {"vendor": "lectra", "product": "modaris", "version_range": ["13.x"]},
  "accepts": ["dxf-aama-named"],
  "parameters": [
    {"name": "unit", "type": "enum", "domain": ["mm", "cm"], "value": "mm", "state": "known"},
    {"name": "cut_sew_swap", "type": "bool", "value": false, "state": "known", "evidence": ["ev:lost"]},
    {"name": "spline_policy", "type": "enum", "domain": ["explode_bulge"], "value": "flatten_chord_0.1mm", "state": "known"}
  ],
  "constraints_ast": [],
  "composition": {"precedence": ["hard_restriction", "factory_override", "preference", "default"]}
}"#).expect("the text is well formed");

let refusals = Profile::from_value(&file).expect_err("two mistakes in the file itself");
let found: Vec<(&str, &str)> = refusals.iter().map(|r| (r.code, r.field.as_str())).collect();
assert_eq!(found, [
    ("profile_parameter_unknown", "parameters[0].name"),
    ("profile_value_outside_domain", "parameters[spline_policy].value"),
]);
```

A reference to evidence that does not exist is the same kind of mistake, and `Profile::read` finds it.

```rust
use sc_profiles::Profile;
use sc_store::parse;
use std::collections::BTreeSet;

let file = parse(r#"{
  "profile_id": "acme-cmt-pt", "schema_version": "2.0", "content_version": "1.3.0",
  "system": {"vendor": "lectra", "product": "modaris", "version_range": ["13.x"]},
  "accepts": ["dxf-aama-named"],
  "parameters": [{"name": "cut_sew_swap", "type": "bool", "value": false, "state": "known", "evidence": ["ev:lost"]}],
  "constraints_ast": [],
  "composition": {"precedence": ["hard_restriction", "factory_override", "preference", "default"]}
}"#).expect("the text is well formed");

let refusals = Profile::read(&file, &BTreeSet::new()).expect_err("it points at nothing");
assert_eq!(refusals[0].code, "profile_evidence_dangling");
assert_eq!(refusals[0].field, "parameters[cut_sew_swap].evidence[0]");
```

## The file

| Field | What it holds |
| --- | --- |
| `profile_id` | Which profile this is: lowercase letters, digits and dashes, starting with a letter |
| `schema_version` | The form of the file. Always `2.0` here, and a content change never moves it |
| `content_version` | What this version of the profile says, as three whole numbers |
| `system` | The system it is for: `vendor`, `product`, `version_range` |
| `accepts` | The artifact targets it takes |
| `parameters` | What is known about this factory, in order |
| `constraints_ast` | The ordered list of typed rules. Use an empty list for a profile without rules |
| `composition` | Its `precedence`, which has one permitted order: `hard_restriction`, `factory_override`, `preference`, `default` |

A field this schema does not have is refused. A field that does nothing should not look as if it did something.

| Target | What it is |
| --- | --- |
| `dxf-aama-named` | DXF with named layers |
| `dxf-astm-num-r13` | DXF with numbered layers |
| `plt` | A plotter file |
| `pdf-a0` | A printable PDF, at A0 or tiled |

### What a version range covers

| Written | Covers | Does not cover |
| --- | --- | --- |
| `13.x` | `13`, `13.0`, `13.2`, `13.2.1` | `14`, `130` |
| `13.2` | `13.2` | `13`, `13.2.1` |

A list covers whatever any of its entries covers. An `x` can only be last, and only after at least one number. Parts compare as written, so `13.0` and `13` are different versions unless a range covers both.

## Typed rules

Each rule names its AST version, stable ID, scope, status, provenance, template and condition.
Version `1` uses the expression types defined in [Constraints](constraints.md).
An ID starts with a lowercase letter and uses lowercase letters, digits and dashes. IDs are
unique within a profile. Scope is `"profile"` or an object naming one target from `accepts`.
Use `"hard"` for a requirement and `"soft"` for a preference.

Put this object in `constraints_ast` to record a requirement on an existing `units` field.

```json
{
  "ast_version": 1,
  "id": "metric-dxf",
  "scope": {"artifact": "dxf-astm-num-r13"},
  "status": "hard",
  "provenance": ["Factory DXF acceptance notes"],
  "template": [
    {"label": "units"},
    {"text": " must be centimetres."}
  ],
  "condition": {"op": "is", "parameter": "units", "value": "cm"}
}
```

Template parts can contain fixed `text`, the `label` of a declared field, or `value_of` a scalar
field. Calling `explain_rule` for the example rule renders “export units must be centimetres.”
A `value_of` part instead reports the current field value, such as “centimetres” or “1520 mm”.
An unknown field appears as “not known” and an unselected choice as “not selected”. An offered
default leaves an unknown field unresolved.

A rule can check a declared **Notch encoding** field with
`{"op":"is","parameter":"notch_encoding","value":"coded_point"}`.
The encoding labels are “coded point” and “drawn notch geometry”.
For a rule whose explanation refers to a declared **Sample notch**,
`{"label":"sample_notch_geometry"}` renders “sample notch”.

| Operator | Other fields | Meaning |
| --- | --- | --- |
| `is` | `parameter`, `value` | The scalar parameter has the specified value |
| `one_of` | `parameter`, `values` | The scalar parameter has one of the listed values |
| `same` | `left`, `right` | Two scalar parameters of the same kind are equal |
| `compare` | `relation`, `left`, `right` | Compare two linear sums |
| `not` | `condition` | The condition is false |
| `all` | `conditions` | Every listed condition holds |
| `any` | `conditions` | At least one listed condition holds |
| `implies` | `if`, `then` | When the first condition holds, so does the second |

A linear sum has `terms`, `constant`, and an optional `unit`. Each term has a numeric
`parameter` and a dimensionless `coefficient`. For example, to express a width allowance, a sum
can have a term with coefficient `1` and parameter `max_cutting_width_mm`, a constant of `25`,
and unit `"mm"`. Use matching units on both sides. Relations are `eq`, `ne`, `lt`, `le`, `gt`
and `ge`. Scalar numeric operands support whole numbers, exact decimal text and fractions such as
`"1/3"`. The writer uses reduced fractions for non-integral rule values. Conditions support up to
28 levels below the outer condition.

| Rule field or token | Meaning |
| --- | --- |
| `condition` | One typed expression |
| `conditions` | The ordered expressions in an `all` or `any` node |
| `left` | The first operand |
| `right` | The second operand |
| `relation` | How the two sums are compared |
| `eq` | Equal |
| `ne` | Unequal |
| `lt` | Less than |
| `le` | Less than or equal |
| `gt` | Greater than |
| `ge` | Greater than or equal |
| `terms` | The scaled parameters in a sum |
| `coefficient` | The exact factor applied to a parameter |
| `unit` | The unit carried by a constant |
| `then` | The expression required when the premise holds |
| `values` | The allowed values in a `one_of` node |
| `value_of` | The current scalar value shown in a template |

### Preview a rule list

Open the project and call `preview_profile_rules` with Inspect and
Propose authority. Give the exact base edition, the next content version
and the complete replacement `constraints_ast` list in the order you
want to keep. In this example, the new edition has one rule.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "next_content_version": "1.1.0",
  "constraints_ast": [
    {
      "ast_version": 1,
      "id": "metric-dxf",
      "scope": {"artifact": "dxf-aama-named"},
      "status": "hard",
      "provenance": ["Factory DXF acceptance notes"],
      "template": [{"label": "units"}, {"text": " must be centimetres."}],
      "condition": {"op": "is", "parameter": "units", "value": "cm"}
    }
  ]
}
```

StitchCAD validates each rule against the base edition's declared
parameters and accepted targets. The preview shows the new rule order,
any discrete constraint conflicts, and the proposed edition path.
An empty list clears all rules in that new edition. For example, remove
the rules scoped to a target before proposing to remove the target.

The preview preserves saved files and the trace. To retain the reviewed
edition, call `stage_profile` with its `profile` value, then call
`save_project` with Commit authority.
[API tool list](api-and-mcp.md#the-tools-and-what-each-needs)

### Reorder saved rules by ID

Choose one field to describe the proposed rule list.

| Request field | What it holds |
| --- | --- |
| `constraints_ast` | Complete typed rules in the intended order |
| `rule_ids` | IDs to retain from the exact base edition, in the intended order |
| `requirement` | One guided choice rule or length limit to append to the exact base edition |

For example, retain these two guided DXF rules and put the version
rule first.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "next_content_version": "1.1.0",
  "rule_ids": ["factory-dxf-version", "factory-drawing-units"]
}
```

Give each retained ID once. Rules left out of the list are removed
from the proposed edition. StitchCAD copies each retained rule's
exact condition, explanation template and provenance from the base
edition. Review the new order and its constraint checks before
staging and saving. [API tool list](api-and-mcp.md#the-tools-and-what-each-needs)

### Preview a guided choice requirement

Give `requirement` to append one hard rule to the base edition. The rule
can require a named choice or a Boolean value for a parameter already
declared in that edition. Give a source for the requirement. With an
`artifact`, the rule applies to that accepted target. Without one, the
rule applies across the profile.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "next_content_version": "1.1.0",
  "requirement": {
    "id": "keep-cut-line",
    "parameter": "cut_sew_swap",
    "value": false,
    "source": "Confirmed construction notes",
    "artifact": "dxf-aama-named"
  }
}
```

For example, the new rule requires the cut boundary on the cut layer.
The preview includes a plain-language explanation, the existing rules
in their saved order, and the constraint checks. If an existing rule
conflicts, inspect the reported conflict before staging the edition.

### Preview a guided length limit

For a declared **Maximum cutting width** or **Minimum knife radius**,
send a `requirement` with one of these relations. Give `value` as decimal
text in millimetres.

| Relation | Requirement |
| --- | --- |
| `at_most` | The length is no greater than the limit |
| `at_least` | The length is no less than the limit |

This rule limits the cutting width to 1500.25 mm for named-layer DXF.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "next_content_version": "1.1.0",
  "requirement": {
    "id": "receiver-width",
    "parameter": "max_cutting_width_mm",
    "relation": "at_most",
    "value": "1500.25",
    "source": "Receiver table",
    "artifact": "dxf-aama-named"
  }
}
```

The engine compares the length exactly. Equality satisfies either relation.
If the saved width is 1500.25 mm, a minimum of 1500.25000000000001 mm
conflicts. The preview retains existing rules and leaves the saved
project untouched until you stage and save the proposed edition.

## Solving the scalar rules

Call `solve_constraints` with a target and the solver's work limit. A call for
`dxf-astm-num-r13` applies profile-wide rules and rules scoped to that DXF target. A call with
`None` applies profile-wide rules. Requesting a target outside `accepts` returns a typed error.

The solver uses the authored order of parameters and their listed domain values.
Boolean choices without an explicit domain try false first. A numeric field with a held value and no declared
domain has just that value in the search. An unknown number with no finite domain remains on
the result's `unresolved_unbounded_fields` list. When an active condition reads that field,
the caller gets a `MissingFiniteDomain` error naming the field. Structured profile values
such as notch geometry remain in the profile for the stages that consume them.

The result contains the kernel's four outcomes and readable explanations. For the rule above,
an unknown export unit remains open, with centimetres as its feasible answer. A profile that
records millimetres gives a proven conflict. Its core names the rule and
`parameters[units]`, and the sentences describe the recorded millimetres and required centimetres.
A resource limit and an exact arithmetic failure each retain their own outcome.

### Checking alternate candidates

`check_candidates` calls a supplied geometry check on concrete scalar candidates in search order.
The caller supplies a maximum candidate count and a single solver work budget for all attempts.
Unknown scalar facts stay in the original discrete result until observations are available.

`check_artifact_candidates` takes the target and the names of the fields it consumes. Every
profile-wide rule and every rule scoped to that target contributes the fields its condition reads.
Other profile fields are outside the search, even on a retry. A value mentioned only in a rule's
explanation retains its authored state in the text.

For example, a PDF asking for a cutting-width check can try 1000 mm and 1520 mm while DXF units
remain open. If a DXF rule requires centimetres, those units re-enter the DXF search and remain
open until someone records them. A missing field requested by an artifact is reported by name.

For example, when a profile permits cutting widths of 1000 mm and 1520 mm in that order, the
checker can reject the first and accept the second. The accepted result retains the first
`GeometryRejection`, including the implicated cutting-width field. A stopped search retains the
original discrete result and identifies why it ended. Excluding all rejected candidates leads to
an exhausted candidate search. The original feasible outcome remains available.

Pass the drawn pattern and each solution to `check_cutting_width` inside the candidate callback.
It measures each cut boundary across its directed grainline, including seam allowances, at whole
micrometre resolution. A 1520 mm panel fits a 1520 mm limit and rejects 1519.9999 mm. The rejection
names the piece and `parameters[max_cutting_width_mm]`. A piece with no measurable boundary or no
grain direction also rejects with that field. Omitting the width parameter supplies no width limit.
Named DXF and HPGL drafts check the net contour when allowance is generated downstream.
An open-allowance review applies neither cutting-width nor knife-radius checks to the omitted
cut contour. A profile rule can independently require one of those fields.

`check_curve_continuity` checks the recipe's source curves, including the join at the closure.
A one-micrometre gap reports the two endpoints and the position of the curve that starts there.
`check_cut_intersections` checks the final offset boundary. A bow-tie cut reports the positions of
the intersecting segments. A visit to the same point by non-neighbours and an overlap also reject.
Pass the profile fields used to produce each geometry input. The rejection retains those fields.

`check_knife_radius` compares the smallest sampled bend of each finished cut to the selected
`min_knife_radius_mm`. A sampled radius of 5 mm passes a 5 mm minimum and rejects a 6 mm minimum
with `parameters[min_knife_radius_mm]`. The estimate uses three consecutive vertices and
treats turns of at least half a radian as corners. A coarse polyline can lose evidence of a tight
curve, so the sampled check alone provides limited coverage. A profile that omits the radius
supplies no limit.

Use `check_offset_knife_radius` while the source [offset](offsets.md) is available. It checks
retained circular and cubic bends using the source geometry and the actual allowance. A coarse
5 mm circular bend can have the same vertices as a polygon and still reject a 6 mm knife limit.
The cubic check also examines the interior of a curve, where the minimum can be tighter than
at either endpoint.

When the named session export applies shrinkage, it checks those retained curves using the
compensation factors. The export accepts unequal axis factors when the lower radius bound meets
the selected minimum. See [DXF output](dxf-output.md).

The [session runner](command-line.md#preparing-a-drawing-for-a-factory-profile) can rerun the current
draft for each candidate and return the drawing that passed. It uses source curvature, so a series
of straight edges with shallow corners keeps its authored shape.

## Composing declarations for a field

`compose_parameter` takes declarations of a single registered parameter. Each
`LayerDeclaration` identifies its source, such as a design restriction or a factory revision.
Hard restrictions narrow the allowed values. A factory override supplies its authored state and
its domain remains a capability limit. A preference can take effect when the stronger layers
leave it available. A default is the weakest preference and retains its origin.

For example, a design can limit DXF to R12 or R13 while a factory declares support for R13 and
R2000. If the factory prefers R2000, the intersection leaves R13. A job preference for R12 is
also excluded. A house default for R13 can then supply the effective preference. The result
carries the factory and job declarations that were excluded, along with the source of the
selected value.

A fixed factory value outside the permitted domain returns the involved sources. Conflicting
declarations at the winning precedence require a choice between their sources. An open
factory observation stays open even when the allowed domain has one value. If its offered
default is excluded, the effective declaration omits that offer and the original source retains it.
For example, a design that limits units to millimetres still needs a human observation when
the factory lists units as unknown.

Boolean fields can list `true` and `false` in candidate order or permit just one of them.
For example, a hard requirement for `cut_sew_swap` with `domain: [false]` keeps the
cut boundary on the cut layer through every retry. A factory observation with a one-value
Boolean domain stays open until observed.

The solver can still evaluate a rule mentioning a registered symbol that an additional layer
excludes. For example, if composition leaves only millimetres, a negated test for centimetres
passes and a hard requirement for centimetres reports a conflict. The saved rule keeps its
original spelling and evidence.

The named DXF session accepts additional layers in `factory_profile.layers` for its format,
allowance, cutting limits, material shrinkage and emitted notch geometry. It also composes
fields read by profile-wide and target-specific conditions that apply to the draft.
The saved profile supplies the factory override and its validated evidence.
Effective scalar declarations feed the solver. The draft companion records
the applied source decisions. See [Command line](command-line.md).

Material restrictions compare complete X/Y pairs. The effective declaration still reads as
a pair. If a treatment permits only `[1, 0]`, a compatible job preference can supply those
percentages. A factory with open shrinkage keeps its observation request and the draft shows
uncompensated geometry. See [DXF output](dxf-output.md).

A tool restriction and job preference can select the same complete V dimensions. For example,
a job can prefer a 4 mm opening and a 6.25 mm depth when its cutting tool permits those values.
The draft only composes this field for a candidate that writes cut notches. If the receiver
generates the allowance, the draft skips the notch layers and records the sources applied
to its other fields.

## A parameter

| Field | What it holds |
| --- | --- |
| `name` | One the schema knows, from the table below |
| `type` | What kind of value it is. It has to be that parameter's own type |
| `domain` | The values it can take, in the order a search would try them. An enum needs one |
| `value` | Its value. What may be here depends on `state` |
| `default` | What a person would be offered for an unknown |
| `state` | What is known about it |
| `evidence` | References to the records behind it |
| `resolve` | How an unknown gets its answer. `ask_human` is the only way so far: a person answers |
| `artifact_effect` | What an unknown does to artifacts: `blocks_release`, or `blocks_all` |
| `transformation_stage` | When a transformation is applied. `post_grade_pre_export` is the only stage so far |
| `provenance` | Where a preference came from, as a sentence |

**The name has to be one this schema knows.** A parameter that nothing reads would change nothing while looking as if it did, which is worse than being told. A profile's domain can narrow the values the table gives, and it cannot add to them.
[Browser allowed-value editor](browser-capabilities.md#edit-allowed-values) ·
[desktop allowed-value editor](native-desktop.md#edit-allowed-values) ·
[browser numeric list editor](browser-capabilities.md#list-allowed-numbers) ·
[desktop numeric list editor](native-desktop.md#list-allowed-numbers)

An edition can include a private `logical_bindings` object. Each key is the
stable logical declaration identity held by the design. Its value is the name
of a parameter declared in this edition.

```json
{
  "logical_bindings": {
    "01ARZ3NDEKTSV4RRFFQ69G5FAV": "notch_geometry"
  }
}
```

The design keeps the same identity when a different edition supplies the
declaration. Looking up the identity returns that edition's parameter with its
state, value and evidence. Changing a binding advances the content version.
An edition without bindings keeps its existing canonical bytes. The map stays
inside the private edition when preparing a public profile packet.

For a semantic notch, the resolver checks the style, the requested context's
depth and width, and the encoding. Style, depth and width select properties
of a compound notch declaration. Production can read `notch_geometry` while
the sample room reads `sample_notch_geometry`. If production depth is 5 mm
and sample depth is 2 mm, a sample lookup returns the 2 mm declaration with
its own state and evidence. The `notch_encoding` role requires that specific
encoding field, even when another factory field also has an enum type.

The notch artifact scope takes the dimensional context and artifact stage as
separate inputs. A preview of production dimensions uses the production values
and the preview policy column. A slit reads style, depth and encoding. A V also
reads width. For example, an unobserved width that blocks all artifacts stays
outside a slit scope when the slit uses a separate depth declaration. For a V,
the same width is part of the decision.

The checked scope can prepare drawn strokes in whole micrometres. For example,
a V with 6.25 mm depth and a 4 mm width supplies 6,250 and 4,000 micrometres to
the writer. The scope still carries the declarations and their provenance.
An observation that allows omission supplies no stroke dimensions. A blocking
observation names the role that needs an answer. The drawn-stroke preparation
refuses a request for coded points.

The canonical drawing can carry a `profile_notch` mark with its anchor, inward
direction and complete `profile_bindings`. The references survive saving and
reading the drawing. A physical writer that would emit the mark requires the
selected profile to prepare its geometry. A view whose contour excludes the cut
mark can leave it out.

Use the [named notch syntax](command-line.md#drafting-a-garment) to attach the references
to a single or double cut notch. The saved design holds semantic references, and a
saved profile supplies the parameter declarations for those references.

The pinned [PDF preview](pdf-output.md#factory-profile-previews),
[named DXF draft](dxf-output.md#drafts-with-factory-profile-format-settings) and
[HPGL draft](command-line.md#exporting-a-factory-profile-hpgl-draft) read the used dimensional
context for each bound cut mark. Their `factory_logical_notches` records include the
requested context, active fields and any omissions. Each artifact's stage still governs
its policy, including when it shows production dimensions.
A slit reads depth and encoding. An open style needs a style observation before
the writer can know which other declarations it will use.
In named DXF, an active role can read a declaration composed from the pinned profile
and job layers. The draft companion preserves both the effective role decision and
the source decision in `factory_composition`.

| Name | Type | Values |
| --- | --- | --- |
| `seam_allowance_policy` | `enum` | `included`, `excluded` |
| `notch_geometry` | `notch_spec` | A shape from `slit`, `V`, `T`, `castle`, `check`, `U`, with `depth_mm`, `sample_mm`, and optional positive `width_mm` |
| `units` | `enum` | `mm`, `cm` |
| `dxf_version_target` | `enum` | `r12`, `r13`, `r2000` |
| `spline_policy` | `enum` | `explode_bulge`, `flatten_chord_0.1mm` |
| `shrinkage_xy_pct` | `vec2f` | Two signed percentages with a `post_grade_pre_export` stage |
| `max_cutting_width_mm` | `f32` | A number above zero |
| `piece_block_required` | `bool` | Yes or no |
| `cut_sew_swap` | `bool` | Yes or no |
| `hpgl_pens` | `pen_map` | A pen number from 1 for each of `cut`, `draw`, `notch`, `drill`, and not all four are needed |
| `min_knife_radius_mm` | `f32` | An optional positive length for bends a knife has to follow |
| `sample_notch_geometry` | `notch_spec` | An independent sample-room shape with `depth_mm`, `sample_mm`, and optional positive `width_mm` |
| `notch_encoding` | `enum` | `coded_point` or `drawn_geometry` |

The first ten fields come from the roadmap's example. `r2000` is a profile token for a DXF version
the current writers cannot produce. Both notch fields require `sample_mm` and preserve it in the
edition. Sample-room exports take the depth from `sample_notch_geometry.value.depth_mm` when that
field supplies the declared geometry. [Browser notch editor](browser-capabilities.md#edit-notch-geometry),
[desktop notch editor](native-desktop.md#edit-notch-geometry)
The named draft applies `depth_mm` to a slit. A V also requires `width_mm` for its transverse
opening. A legacy profile can omit width and remains readable. See [DXF output](dxf-output.md).

An open pair such as `shrinkage_xy_pct` keeps its observation request. Named DXF and HPGL drafts
badge uncompensated geometry and record the declared stage. With `blocks_all` they refuse both files.
A recorded pair such as `[2, -1]` compensates for two percent X shrinkage and one percent Y
expansion at that stage. The canonical profile retains the original pair and the draft
record shows the applied field. [DXF output](dxf-output.md) · [HPGL output](interchange-dialects.md) ·
[Browser material shrinkage editor](browser-capabilities.md#edit-material-shrinkage) ·
[desktop material shrinkage editor](native-desktop.md#edit-material-shrinkage)

An open `seam_allowance_policy` that permits drafting leaves the cut contour and
its notches out of an HPGL review. The plot shows that the cut contour is open,
and the record retains the resolution request. A resolved `included` policy plots
the allowance-bearing boundary. A resolved `excluded` policy plots the net boundary
with a downstream notice. [HPGL output](interchange-dialects.md)

When HPGL uses an open `notch_geometry` that permits drafting, the plot keeps the
cut contour and qualifies the omitted strokes. A plot with no cut notches has no
notch-geometry dependency unless an active profile rule reads it. A resolved slit or V
uses the recorded physical dimensions after material compensation. [HPGL output](interchange-dialects.md)

An assumed or preferred plotter pen map is marked on the plot. The plot also identifies assumed
scalar values and scalar preferences that the accepted candidate used or replaced. When it
replaces a preference, the companion preserves the preferred and used values. [HPGL output](interchange-dialects.md)
[Browser plotter pen editor](browser-capabilities.md#assign-plotter-pens) ·
[desktop plotter pen editor](native-desktop.md#assign-plotter-pens)

### The types say no floating point

The roadmap calls two types `f32` and `vec2f`, and those names are kept so that a file matches it. What is behind them is exact. A whole number is written as a number, anything else as decimal text such as `"1520.5"`, up to 18 digits, because this project's text files have [no floating point](project-store.md). `1520`, `"1520"` and `"1520.0"` are one value with one spelling, so they cannot look like a change in content.

### What each state allows

| State | `value` | `default` | `resolve` | Also |
| --- | --- | --- | --- | --- |
| `known` | Needed | Refused | Refused | Should cite `evidence` |
| `assumed` | Needed | Refused | Refused | A person's recorded assumption, and not evidence |
| `unknown` | **Refused** | Allowed | Needed | May carry `artifact_effect` |
| `choice` | Refused | Refused | Refused | Needs a `domain`, or to be a `bool` |
| `preference` | Needed | Refused | Refused | Needs `provenance` |

**An unknown never holds a value, and a default never becomes one.** A plausible unit can still produce a pattern nobody can use. An unknown may have no default at all, because inventing one would be the very thing this is against. The roadmap's sentence "value OR default" is read here as "not both".

`derived`, the sixth word in [the state vocabulary](ontology.md), is refused here. A derived value is computed from others, and a profile has no formulas.

`known_without_evidence` lists what says it is known and cites nothing. The roadmap's own example has six of these, so it cannot be a refusal, but "known" means a fact with evidence behind it, so it is listed and not hidden.

## When the content version moves

`content_digest` is the digest of what a profile says, leaving out its two version labels. `check_succession` compares two versions of one profile.

```rust
use sc_profiles::{check_succession, Profile};
use sc_store::parse;

let at = |version: &str, swap: bool| {
    let text = format!(r#"{{
      "profile_id": "acme-cmt-pt", "schema_version": "2.0", "content_version": "{version}",
      "system": {{"vendor": "lectra", "product": "modaris", "version_range": ["13.x"]}},
      "accepts": ["plt"],
      "parameters": [{{"name": "cut_sew_swap", "type": "bool", "value": {swap}, "state": "known"}}],
      "constraints_ast": [],
      "composition": {{"precedence": ["hard_restriction", "factory_override", "preference", "default"]}}
    }}"#);
    Profile::from_value(&parse(&text).expect("well formed")).expect("it validates")
};

assert!(check_succession(&at("1.3.0", false), &at("1.4.0", true)).is_ok());
let code = |later| check_succession(&at("1.3.0", false), &later).expect_err("refused").code;
assert_eq!(code(at("1.3.1", false)), "profile_version_without_change");
assert_eq!(code(at("1.3.0", true)), "profile_change_without_version");
```

| Refusal | Means |
| --- | --- |
| `profile_version_without_change` | The label moved and the content is identical |
| `profile_change_without_version` | The content changed, and the version did not rise |
| `profile_identity_changed` | These are two different profiles |

## Every refusal

| Code | Raised when |
| --- | --- |
| `profile_field_unknown` | A field this schema does not have |
| `profile_field_missing` | A field it needs is not there |
| `profile_field_malformed` | A field's form is wrong: a list where a number goes, a width at zero |
| `profile_schema_version` | The file is another schema |
| `profile_parameter_unknown` | A parameter this schema does not know |
| `profile_parameter_repeated` | A parameter given twice |
| `profile_type_mismatch` | A parameter declared as a type that is not its own |
| `profile_pin_mismatch` | The DXF request pins a different profile ID, schema version or content version |
| `profile_target_not_accepted` | The selected profile does not declare the requested DXF target |
| `profile_token_unknown` | A token nothing here understands |
| `profile_value_outside_domain` | A value or default its own domain does not list |
| `profile_state_conflict` | What a parameter holds does not go with its state |
| `profile_state_unavailable` | The state `derived`, which a profile cannot hold |
| `profile_stage_wrong` | A transformation's stage is missing or wrong, or a stage on what is not one |
| `profile_precedence_wrong` | The layers are not in their one order |
| `profile_constraint_version` | The rule uses an unsupported AST version |
| `profile_constraint_duplicate` | A rule ID is already declared |
| `profile_constraint_scope` | An artifact rule names a target outside `accepts` |
| `profile_constraint_parameter` | An expression or template names an undeclared parameter |
| `profile_constraint_type` | An expression needs a different parameter kind or operand |
| `profile_constraint_operator` | A condition names an unknown operator |
| `profile_constraint_units` | Terms or sums disagree on their units |
| `profile_constraint_depth` | The condition exceeds the nesting limit |
| `profile_evidence_dangling` | An evidence reference points at nothing |
| `profile_evidence_scope` | The observation concerns a different field, value, profile or receiver |

## Evidence for one claim

Read an observation with `EvidenceRecord::read`. It binds one profile field and exact value to one
receiver version, import recipe and set of artifact digests. The observed value uses the same
types as the profile. An acceptance for DXF in millimetres applies to the recorded field, settings
and bytes. A new receiver version, import setting or digest changes the scope.

```json
{
  "schema_version": 1,
  "id": "ev:2026-07-14:units#acme",
  "claim": {
    "profile_id": "acme-cmt-pt",
    "content_version": "1.3.0",
    "parameter": "units",
    "value": "mm"
  },
  "system": {"vendor": "lectra", "product": "modaris", "version": "13.2"},
  "target": "dxf-aama-named",
  "import_settings": {"units": "mm"},
  "artifact_hashes": {
    "exports/skirt.dxf": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
  },
  "procedure": "Import the named DXF and check its reference square.",
  "observer": "Factory test operator",
  "date": "2026-07-14",
  "result": "accepted"
}
```

Artifact paths are relative to the project and SHA-256 digests are lowercase. The date uses
YYYY-MM-DD and the outcome is accepted, rejected or inconclusive. A replacement observation has
its own identifier and may cite an active predecessor of the same scope in `supersedes`.

Load the project ledger with `EvidenceLedger::load`. Append observations and withdrawals, then
use `EvidenceLedger::stage` on the loaded project before its atomic save. Staging preserves the
existing event sequence as a prefix and refuses a changed or removed event. The file lives at
`profiles/evidence.json`. An observation and a withdrawal each have their own identifier.

A withdrawal names the observation in `revokes` and records its observer, date and reason.
For example, the badge for the exact run above can start as accepted, become rejected when a
corrected observation supersedes it, then become revoked when the corrected observation is
withdrawn. Both observations are still available by ID. Independent active observations that
disagree give a conflicting badge. A query with different settings, receiver version, parameter
or artifact bytes gets its own view.

Use `Profile::read_with_ledger` when opening a profile with saved evidence. Each citation must
name an observation that matches the profile ID, parameter and its held or selectable value.
The profile must admit the observation's receiver and artifact target. An observation can have
an older profile version. For example, version 1.3.1 can add a citation to an unchanged width
observed under 1.3.0. That badge still applies to the exact 1.3.0 claim. A withdrawal remains
readable by ID and changes the scoped badge to revoked when it removes the last active evidence.

### Inspect a saved edition's uncertainty

Open the project and call `inspect_profile_uncertainty` with Inspect
authority and the exact pin. For example, use the following arguments.

```json
{"profile_id":"cutting-room","content_version":"1.0.0"}
```

Each field includes its saved declaration and the observed claims in
its supported receiver and artifact envelope. Inspect the declaration
for its state, value or proposed default, citations, resolution and
explicit artifact effect. An empty claim list means the ledger has no
observations in that envelope for this field.

Each claim has its own badge. For example, if two runs on the same
DXF, receiver version, settings and procedure give opposing results,
that claim is conflicting. A run with different settings or artifact
bytes has its own badge. The observation IDs, statuses, observers and
dates inside each claim follow ledger order.

An open units field can have an accepted observation of millimetres.
Its declaration still has no value and the observed claim reports
`matches_value` as false. The saved version, value, receiver, settings,
byte digests and procedure are all available to check before using
that result. The report is read-only. Its `format_options` list gives
the supported policy stages for each accepted target with format checks.
See [release policy](release-contract.md) for all production checks.

### View uncertainty and evidence in the browser

In **Factory Profile**, view a saved edition and select **Uncertainty
and evidence**. Each field shows its saved state, with open fields
expanded. Open an individual field to inspect its value or offered
default, possible choices, declared artifact effect and citations.

Expand a claim to read the observed edition, receiver and artifact
settings, digests and procedure, and the observations behind the badge.
For example, an open units field can show an accepted observation of
millimetres while the offered default and the human resolution remain
visible. Two different artifact digests lead to two claim entries.
Choosing another edition closes the current report.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
labels such as **Offered default** and the **Conflicting** badge expand.
The claim’s recorded value, observation IDs and each digest remain
visible with their original characters.

### View uncertainty and evidence on desktop

In **Factory Profile**, view a saved edition and choose **Uncertainty
and evidence**. Open a field to read its saved declaration, offered
default, possible choices, export effect and citations. Open fields
start expanded. This also works for a saved project without a drawing.

For example, expand **Drawing units** and open the **Conflicting**
claim. Read the observed edition, value, receiver, settings, artifact
digests and procedure. The rows below identify which observations
are active or withdrawn and show who ran each one and when. A claim
about a different file has its own badge. Choosing another edition
closes the report.

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the desktop field states and claim labels. Each digest keeps
its own line, and the observation order follows the saved ledger.

### Inspect format inputs for an artifact

Call `inspect_profile_format_policy` with Inspect authority after
opening the project. Give the profile ID, version, target and stage.
For example, query the named DXF draft as follows.

```json
{"profile_id":"cutting-room","content_version":"1.0.0","target":"dxf-aama-named","stage":"draft"}
```

The named DXF checks units, dialect and cut-layer mapping. For an HPGL
draft use `plt` to check the pen assignments. For a PDF preview use
`pdf-a0` and `preview` to check the legend units. Use `production` with
any of these targets to read that stage's format policy.

Each row shows the saved declaration, its policy disposition, whether
preference provenance must be visible and the route to a value. An
unknown unit with a millimetre default still blocks a named DXF.
A cut-layer choice reports `solve_choice` until the solver can select
a value for the actual drawing. These checks cover format inputs before
geometry, constraint solving and the rest of the production checks.

### Check format inputs in the browser

Open **Format inputs** inside **Uncertainty and evidence**. Choose an
accepted format and an available stage, then select **Check format
inputs**. Named DXF and HPGL offer **Draft** and **Production check**.
PDF offers **Preview** and **Production check**. Editions with no
accepted format covered by these checks show an empty state.

For example, the named DXF draft can show **Drawing units · Blocked**
with an offered millimetre default. A cut-layer choice can show
**Solver choice for the drawing**. Select **Inspect field** to open and
focus its saved declaration and evidence. Changing the format, stage
or edition clears the previous result. The check leaves the saved
edition untouched and creates no export.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
stage names and decisions such as **Blocked** expand. **Inspect field**
still opens the checked field, with the original default and evidence.

### Check format inputs on desktop

View the saved edition and open **Uncertainty and evidence**, then
**Format inputs**. For example, choose **A0 PDF** and **Preview**, then
select **Check format inputs**. An open units field can show
**Blocked** and **Ask a person** even when it offers a default.
Choose **Inspect field** to open and focus that declaration and its
observations. Choose **Production check** to check the same input for
the production stage. Changing the stage, target or edition clears the
result. This works before drafting and leaves the project untouched.

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the desktop stage and decision labels. For example, an open PDF
units field still shows its offered default, and **Inspect field** moves
focus to that field’s observations.

### Preview an observation

Open the project and call `preview_profile_observation` with Inspect
and Propose authority. Put the complete observation from the example
above in the `observation` field. The preview checks the exact saved
edition, declared field, receiver version and accepted target. It
also checks that the observation ID is available and that any
`supersedes` reference names an active record with the same scope.

For example, record the result of testing the cut layer with a receiver
while the cut layer answer is still open. The preview returns the
canonical observation and ledger path. The observation can become a
citation after it enters the ledger and the field matches its scope.
The recorded outcome comes from the operator's procedure. Previewing
makes no changes to the ledger or the saved edition.

### Save an observation

With Commit authority, pass the reviewed `observation` to
`stage_profile_observation`. The command checks its scope and predecessor
again, appends the event to the pending private ledger, and returns
the ledger path. Call `save_project` to write the project atomically.

For example, to correct an earlier cut layer result, use a new ID and
name the original observation in `supersedes`. Saving keeps the old
event and appends the correction. If the project was saved elsewhere
after it was opened, reopen it and review the change against the
updated ledger before trying again.

### Preview a withdrawal

Open the project and call `preview_profile_withdrawal` with Inspect
and Propose authority. For example, give this new withdrawal ID and
name an active observation you need to withdraw.

```json
{
  "revocation": {
    "id": "ev:2026-07-14:units-withdrawal",
    "revokes": "ev:2026-07-14:units#acme",
    "observer": "Factory test operator",
    "date": "2026-07-14",
    "reason": "The operator withdrew this receiver run."
  }
}
```

Review the withdrawal, original observation and ledger path in the
reply. The preview checks the date, fresh ID and active subject. An
observation already replaced or withdrawn is ineligible.

### Save a withdrawal

With Commit authority, pass the reviewed `revocation` from the preview
to `stage_profile_withdrawal` in the same one-field object. The command
rechecks the ID and subject against the current session ledger. It
appends the withdrawal and returns `profiles/evidence.json`. Call
`save_project` to write the ledger. In a CLI session, use
`stage_profile_withdrawal` with the same `revocation`, followed by `save`.

After reopening, `list_profile_evidence` includes the original
observation with status `revoked`. Earlier records and saved profile
editions keep their contents. If another session saved the project
first, reopen and review the withdrawal against the latest ledger.

### Review a withdrawal in the browser

In **Factory Profile**, view a saved edition and open **Edit evidence
citations**. Choose the field and select **Withdraw** beside an active
observation to fill its ID. To enter a known ID directly, use
**Withdraw an observation** in the saved-edition panel.

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the browser withdrawal form, review labels and save messages.
The observation ID filled by **Withdraw** remains exact. When entering
an ID directly, copy it from the evidence row, including any punctuation.

Give the withdrawal a new ID, your name, the date and a reason. For
example, use `ev:2026-07-14:units-withdrawal` when the test run above
was withdrawn. Select **Preview withdrawal** and check the reason and
ledger path under **Proposed withdrawal**. Review the original observed
value, receiver, import settings and artifact digests in the same
panel. Preview is read-only. Editing a form field clears the review.

Select **Save reviewed withdrawal** to append the checked withdrawal to
the open project image, then use its download to keep the update. Open
the edition and choose the field under **Edit evidence citations** to
see **Withdrawn** beside the original observation. The recorded result
and citation IDs are still available for review.

### Record an observation in the browser

In **Factory Profile**, open **Saved editions**, choose an edition and
select **View edition**. Open **Record an observation**, choose a
declared field and enter the observed value. The editor uses the
saved profile name and receiver. Give the exact receiver version and
choose one of the edition's accepted artifact targets.

For example, select **Maximum cutting width**, enter `1500.25` mm,
choose **Named-layer DXF** and paste the tested DXF path and its
SHA-256 digest in the artifact JSON object. Enter the import settings
as a JSON object and record the procedure, observer, date and result.
Choose **Preview observation** to review those details. For a known
older observation you are correcting, provide its ID in **Supersedes
observation ID** and use a new ID for the proposed record.

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the form labels, typed value hints, review headings and save
messages. The reviewed ID, observed value, receiver version, JSON
settings, SHA-256 digest and ledger path retain their exact text.

The form offers named choices for enum and Boolean fields. Enter
lengths as numbers and compound fields as JSON, such as a pen map
with a `draw` assignment. In a JSON field, write decimals as text.
For example, enter `{"scale":"0.99"}` for an import scale.

Under **Proposed observation**, check the edition, receiver, artifact,
procedure and result. For example, confirm observation `ev:cut-line`
names the tested DXF and edition `1.0.0` before selecting **Save reviewed
observation**. This appends the checked observation to the private
ledger and returns focus to the edition chooser. Editing a field
requires a fresh preview. Use **Save project image** to download the
project with the new observation. To cite it, reopen the saved edition
and use **Edit evidence citations** on a field matching its scope.

### Record an observation on desktop

Open the saved project folder and choose **Factory Profile**, then
**Saved editions**. View the edition and select **Record an
observation**. Choose a declared field and enter the receiver version,
artifact target, settings and outcome from the procedure you ran.
The form uses the same value controls and exact number format as the
[browser editor](#record-an-observation-in-the-browser).

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the desktop form labels, typed value hints, review heading and
save action. The review preserves the exact observation ID, digest,
JSON settings, observed value and receiver version.

For example, to review an observation while the cut layer answer is
open, select the cut layer field and the observed boundary. Provide
the tested DXF path and digest, operator, date and result. Select
**Preview observation** to check the artifact, recorded result and
ledger path under **Proposed observation**. Select **Save reviewed
observation** to append the record to the private ledger in the open
project folder. While the save runs, the editor shows **Saving project
changes…**. Edits require a fresh preview. If the project changes on
disk before the save, reopen it and review the new observation against
the updated ledger.

### Review a withdrawal on desktop

Open the project folder and view a saved Factory Profile edition. Use
**Edit evidence citations** to find the field and select **Withdraw**
beside an active observation. For a known ID such as
`ev:2026-07-14:units#acme`, select **Withdraw an observation** and enter
the ID directly.

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the desktop withdrawal form, review labels and save action. The
form trims surrounding whitespace before preview. The observation ID,
observer, date and reason retain the remaining text.

Enter a new withdrawal ID, the observer, date and reason. Select
**Preview withdrawal** to check the proposal against the open project's
ledger. Under **Proposed withdrawal**, check the original observation
ID and the new reason, then review the original value, receiver,
procedure and artifact digests. Editing the form clears the preview.

Select **Save reviewed withdrawal** to append the checked event to the
private ledger in the open project folder. Use **Edit evidence citations**
to inspect the original observation with status **Withdrawn**. The saved
edition still references its original evidence IDs. If the project was
saved elsewhere before the withdrawal, reopen it and review the updated
ledger before saving.

### Evidence for restricted Booleans

A Boolean choice or preference can cite an observation for a selectable
value. For example, a field limited to false can cite a false observation.
An observation of true is outside that field's scope. An unrestricted
Boolean can cite either value when the rest of the claim matches.

An edition saved before the D516 repair may appear in **Saved editions**
with an evidence scope diagnostic. Read its saved declaration from the
project and prepare a corrected copy with a higher content version. Keep
only citations matching the field's value, receiver and accepted target.
Use `stage_profile` and `save_project` to append the corrected edition.
The original edition and evidence ledger retain their saved bytes.

### Find evidence for a saved field

Open the project and call `list_profile_evidence` with Inspect authority.
For example, to find observations matching the cut layer setting in
edition 1.0.0, use the exact profile name, edition and field.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "parameter": "cut_sew_swap"
}
```

The list follows ledger order and includes only observations that match
the field's value or allowed choices, profile, receiver and accepted
target. A record from a later edition is outside that scope. An open
field or a field with no matching observations gives an empty list.

| Status | Meaning |
| --- | --- |
| `active` | The observation remains current for its exact claim |
| `superseded` | A later observation replaced this record for the same claim |
| `revoked` | The observation was withdrawn |

Each row retains the observation, including its recorded result, source
and artifact hashes. Listing leaves the profile and evidence ledger
intact. [API tool list](api-and-mcp.md#the-tools-and-what-each-needs)

### Review citation changes

Use the observation IDs from **Find evidence for a saved field** to
review new citations for one declared parameter. Call
`preview_profile_citations` with Inspect and Propose authority. For
example, add a matching cut layer observation to the next edition.

```json
{
  "profile_id": "cutting-room",
  "content_version": "1.0.0",
  "next_content_version": "1.1.0",
  "citations": {
    "parameter": "cut_sew_swap",
    "evidence": ["ev:cut-line"]
  }
}
```

Give the complete list you want to cite. An empty list clears the
citations for that field. The preview checks the observation scope and
keeps the saved value, domain and rules exact. To save, pass the
reviewed profile to `stage_profile`, then call `save_project`.
Earlier editions and the ledger keep their original bytes.

### Edit evidence citations in the browser

In **Factory Profile**, open **Saved editions**, choose an edition and
select **View edition**. Open **Edit evidence citations** and choose a
declared field. The list shows matching observations with their current
status, recorded result, observed value, receiver, target, observer,
date and procedure. Existing citations are checked. A field without
matching observations displays an empty list message.

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the status, result and citation controls while keeping observed
values and IDs exact. **Withdraw** on an active observation opens the
withdrawal form with that observation selected.

For example, for a saved cut layer answer, select a new observation
whose receiver and result match the evidence you want to cite. Leave
any earlier observations checked to retain their citations. Uncheck a
citation to remove it from the proposed edition. The remaining
citations keep their saved order, and newly selected ones follow in
ledger order.

Enter the next edition and select **Preview change**. Review the
proposed field and its citations, then select **Save reviewed change**.
Changing the field, checkboxes or version requires a fresh preview.
The saved value, domain, rules and earlier editions remain exact. Use
**Save project image** to download the project with the new edition.

### Edit evidence citations on desktop

Open the saved project folder and choose **Factory Profile**, then
**Saved editions**. View the edition and select **Edit evidence
citations**. Select a declared field to see its matching observations
and the citations it already carries. The observation statuses and
selection order follow the same rules as in the
[browser editor](#edit-evidence-citations-in-the-browser).

The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands observation status, result and citation controls. Observed
values and IDs stay exact. **Withdraw** opens the withdrawal form for
the active observation named by that button.

For example, to keep a current cutting-width observation and drop a
withdrawn citation, leave the current one checked and clear the
withdrawn one. Enter the next edition and select **Preview change**.
Check the proposed citations and select **Save reviewed change** to
write the new edition into the project folder. Reopen that edition to
review its saved citation list. The earlier editions and ledger
retain their original bytes.

## A profile on the shelf

The test reads the roadmap example and checks the canonical output against the recorded digest.
It also round-trips typed rules and checks the field paths returned for malformed rules.

```text
$ cargo test -p sc-profiles --test schema
```

**What this does not show.** That any factory's profile looks like this: the example is the roadmap's, invented for illustration, and no factory has been asked. That the ten parameters are enough, which only real factories can say. That `V`, `slit` and the others are the shapes a factory means by those words: they come from a reading of the layer numbers in a [sample of the standard](grade-rules.md), and no sewing expert has reviewed them.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `G4-PROFILES.2` | The leaf for rules in a profile |
| `G4-PROFILES.3` | The leaf for solving over them |
| `G4-PROFILES.6` | The leaf for evidence records |
| `G4-PROFILES.7` | The leaf for what an unknown does to an export |
| `G4-PROFILES.8` | The leaf for layering profiles |
| `G4-PROFILES.9` | The leaf for an editor |
| `Profile::read` | Reads a file and follows its evidence references |
| `Profile::read_with_ledger` | Checks each profile citation against the saved observation and its scope |
| `editions` | Checked private profile editions in the open project |
| `diagnostics` | The path and reason for each edition that could not be read |
| `constraint_checks` | Discrete rule results and explanations for the candidate edition's targets |
| `next_content_version` | The edition number requested for the parameter change |
| `ProfileShareRole` | Contributor, domain expert or maintainer for this public packet |
| `contributor` | The person who consents to release the previewed packet |
| `approval_statement` | Writes the exact canonical action, role and public packet digest |
| `ProfileShareAuthority` | Supplies an application's trusted identity and role verification |
| `authorize_profile_share` | Requires matching human decisions and different reviewers |
| `authorize_profile_share_handoff` | Requires human contributor consent for sharing the packet with reviewers |
| `compose_parameter` | Composes one field from explicitly ranked declarations with named sources |
| `LayerDeclaration` | A declaration, its precedence layer and the source that supplied it |
| `ComposedParameter` | The chosen declaration, permitted domain and decisions for the other declarations |
| `Parameter::from_value` | Reads one declaration using the profile registry and state rules |
| `EvidenceRecord::read` | Reads an immutable observation scoped to one exact profile claim |
| `EvidenceLedger::load` | Reads and validates the project's observation and withdrawal history |
| `EvidenceLedger::stage` | Stages the append-only history for the project's next save |
| `observation` | The complete typed evidence record supplied to the observation preview |
| `revocation` | The complete withdrawal record supplied to the withdrawal preview |
| `evidence_scopes` | Exact observed claims for a saved field, each with its own badge and history |
| `scope` | The observed field, value, receiver, target, settings, artifact digests and procedure |
| `matches_value` | Whether the observed value is held or selectable in the queried edition |
| `badge` | The current evidence result for one exact claim scope |
| `format_options` | Accepted export targets with their supported format-policy stages |
| `format_fields` | Required format declarations with the writer's uncertainty disposition |
| `solve_choice` | A format value awaits a selection by the profile constraint solver |
| `profiles/evidence.json` | Project-relative evidence ledger |
| `supersedes` | The earlier observation that a new one cites for replacement |
| `revokes` | The active observation that a withdrawal ends |
| `2.0` | The schema this reads |
| `vendor` | Who makes a target system |
| `product` | What that system is |
| `version_range` | Which of its versions a profile is for |
| `precedence` | The order layers win in |
| `hard_restriction` | A limit nothing overrides |
| `factory_override` | What this factory says |
| `preference` | An overridable default. Also a parameter's state |
| `default` | The weakest layer. Also a parameter's field |
| `13.x` | 13 and everything under it |
| `13.2` | That version only |
| `13` | A version |
| `13.0` | A version |
| `13.2.1` | A version |
| `14` | A version |
| `130` | A version |
| `x` | The last part of a range that covers what is under it |
| `ask_human` | A person answers |
| `blocks_release` | No production release until it is answered |
| `blocks_all` | No artifact until it is answered |
| `post_grade_pre_export` | After grading and before export |
| `logical_bindings` | Private map from stable logical identities to this edition's declared parameters |
| `sample_notch_geometry` | Independent notch dimensions for a selected sample binding |
| `notch_encoding` | Registered physical representation selected by a bound encoding role |
| `notch_artifact_scope` | Checks the used logical notch fields and returns their artifact dispositions |
| `drawn_notch_geometry` | Prepares exact stroke dimensions or reports an omission or refusal |
| `profile_notch` | Cut-edge mark with logical declarations for its physical geometry |
| `profile_bindings` | The mark's style, encoding, and separate sample and production dimension identities |
| `factory_logical_notches` | Pinned PDF, named DXF and HPGL companion decisions for bound cut marks |
| `coded_point` | Encode the notch as a point and related attributes |
| `drawn_geometry` | Encode the notch as explicit strokes |
| `included` | The allowance is in the outline |
| `excluded` | The allowance is not in the outline |
| `mm` | Millimetres |
| `cm` | Centimetres |
| `r12` | DXF release 12 |
| `r13` | DXF release 13 |
| `r2000` | DXF release 2000 |
| `explode_bulge` | Curves as arcs |
| `flatten_chord_0.1mm` | Curves as straight runs within a tenth of a millimetre |
| `enum` | One token from a list |
| `notch_spec` | A notch's shape |
| `vec2f` | Two exact numbers |
| `f32` | One exact number |
| `bool` | Yes or no |
| `pen_map` | A pen for each function |
| `slit` | A notch that is a cut |
| `V` | A notch that is a V |
| `T` | A notch that is a T |
| `castle` | A notch that is a castle |
| `check` | A notch that is a check |
| `U` | A notch that is a U |
| `code` | A notch's shape, in a `notch_spec` value |
| `depth_mm` | A notch's depth |
| `sample_mm` | A required stored notch value. Sample-room geometry uses the independent sample declaration’s `depth_mm` |
| `width_mm` | The explicit transverse width of a notch |
| `cut` | A plotter's cutting function |
| `draw` | A plotter's drawing function |
| `notch` | A plotter's notching function |
| `drill` | A plotter's drilling function |
| `"1520.5"` | A number as text |
| `1520` | A number |
| `"1520"` | A number as text |
| `"1520.0"` | The same number as text |
| `known` | A fact |
| `assumed` | A recorded assumption |
| `unknown` | Nobody has observed it |
| `choice` | The solver selects |
| `derived` | Computed from others |
| `known_without_evidence` | What says it is known and cites nothing |
| `content_digest` | The digest of what a profile says |
| `explain_rule` | Renders one rule using its stored template and the profile's field labels and current values |
| `solve_constraints` | Runs the finite-domain solver on a profile's applicable scalar rules |
| `check_candidates` | Checks successive feasible candidates within a shared work budget |
| `check_artifact_candidates` | Checks candidates using only fields read by an artifact or its active conditions |
| `artifact_rule_fields` | Returns the fields read in the current target's applicable conditions |
| `check_curve_continuity` | Validates the joins of a candidate's source curve chain |
| `check_cut_intersections` | Checks a candidate's final cut boundary for intersecting segments |
| `check_cutting_width` | Checks each drawn cut boundary against the selected cutting width |
| `check_knife_radius` | Compares the sampled cut bend against the selected minimum knife radius |
| `check_offset_knife_radius` | Compares retained circular and cubic bends against the selected minimum knife radius |
| `check_transformed_offset_knife_radius` | Checks conservative bounds for retained bends after compensation |
| `parameters[max_cutting_width_mm]` | Field implicated when a piece exceeds the selected width |
| `parameters[min_knife_radius_mm]` | Field implicated when a piece has a bend tighter than the selected radius |
| `GeometryRejection` | The geometry check's reason and the profile fields it implicates |
| `unresolved_unbounded_fields` | Unknown scalar facts that have no finite domain and are unused by the active conditions |
| `MissingFiniteDomain` | The active conditions require a numeric fact with no observed value or finite domain |
| `MissingArtifactField` | The requested artifact names a field that the profile does not declare |
| `check_succession` | Compares two versions of a profile |
