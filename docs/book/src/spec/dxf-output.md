# DXF output

A factory's cutter reads DXF. The `write_dxf` function writes the one target G2 names, `dxf-aama-named`: AAMA named layers on release R12, polyline contours, one size.

A [prepared release candidate](command-line.md#preparing-a-named-dxf-release-candidate)
uses checked cut-plan text for each piece block. Its provenance companion binds
each printed string to the corresponding piece under `cut_labels`.
[The interchange chapter](interchange-dialects.md) says why interchange is a closed list of targets rather than one format with options.

The reference skirt's named file is regenerated from `conformance/reference-skirt/session.json`
and checked against its frozen SHA-256 digest. [Graded exports](grading.md#the-three-modes) also produce
numbered R13 files. Those files assign hexadecimal handles in serialization order to the layer
table, its entries, and all drawing records, including vertices and block delimiters.
`$HANDSEED` records the next unused handle. See Autodesk's [symbol table group codes](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-DXF/files/GUID-8427DD38-7B1F-4B7F-BF66-21ADD1F41295.htm)
and [entity group codes](https://help.autodesk.com/cloudhelp/2023/ENU/AutoCAD-DXF/files/GUID-3610039E-27D1-4E23-B6D3-7E60B22BB5BD.htm).

On 2026-11-08 the hosted ezdxf reader found matching entities in the examples and repaired the
layer-table handle in three numbered files. Tests now check every emitted handle and compare the
remaining groups to their frozen references. The reader regenerates the notch and numbered grading
examples under `target/dxf_oracle/` for each run. Its post-fix hosted verdict is pending. G6 owns
acceptance by a CAD receiver.

```bash
python3 -I -B docs/tasks/artifacts/dxf_oracle/read_with_ezdxf.py --plain-only
```

Omit `--plain-only` on a runner with ezdxf to audit the regenerated files with the independent library.

```rust
use sc_artifacts::{write_dxf, DrawnPiece, Flattening, Line, LineSemantics, Pattern};
use sc_geometry::Point;

let p = |x, y| Point::new(x, y).expect("in range");
let pattern = Pattern {
    seams: vec![],
    repairs: vec![], fits: vec![], pockets: vec![], buttons: vec![],
        style: "skirt".to_owned(),
    design: "01ARZ3NDEKTSV4RRFFQ69G5FAV".to_owned(),
    revision: "1".to_owned(),
    pieces: vec![DrawnPiece {
        name: "front".to_owned(),
        size: "M".to_owned(),
        quantity: 2,
        cut: vec![p(-1_000, -1_000), p(11_000, -1_000), p(11_000, 11_000), p(-1_000, 11_000)],
        sew: vec![p(0, 0), p(10_000, 0), p(10_000, 10_000), p(0, 10_000)],
        grain: Line { from: p(5_000, 1_000), to: p(5_000, 9_000) },
        internal: vec![],
        marks: vec![],
        closures: vec![],
        grade_points: vec![],
        labels: vec![],
    }],
};
let flat = Flattening { bound: 100, achieved: 40 };
let artifact = write_dxf(&pattern, LineSemantics::CutAsCut, flat).expect("writes");
assert!(artifact.text.contains("AC1009"));
assert!(artifact.text.contains("\n  2\nfront_M\n"), "a block named [piece]_[size]");
assert!(artifact.text.contains("\n 10\n-1.000\n"), "millimetres to three places, so every micrometre is exact");
assert!(artifact.text.ends_with("  0\nEOF\n"));
assert!(artifact.record.contains("\"target\": \"dxf-aama-named\""));
```

## What goes where

| Layer | Carries |
| --- | --- |
| `CUT` | The cut boundary, as a closed polyline |
| `DRAW` | The sew line, as a closed polyline, and the directed grainline |
| `INTCUT` | Internal lines such as dart legs and folds |
| `NOTCH` | V and slit notches |
| `DRILL` | Drill holes, as closed polylines of two half circles, so a circle is carried exactly |
| `TEXT` | Label lines, one entity each, including the piece's name, size, quantity and style |

Each piece is one `BLOCK` named `[piece]_[size]` with an `ENDBLK` delimiter. The top-level `INSERT`
places it. A piece can hold `POLYLINE`, `VERTEX`, `SEQEND`, `LINE` and `TEXT` entities. The writer
declares all six layers in its layer table, even when a drawing has no entities on one of them.

The file holds millimetres to three places, so each value reads back to the exact micrometre. DXF has no unit of its own, so the unit is in a comment at the top and in the record.

## Which line is on the CUT layer

`LineSemantics` chooses, with no default, because a receiver reading the wrong line is a top cause of rejection. `SewAsCut` puts the sew line on `CUT` and the cut boundary on `DRAW`, for receivers that expect that. Only the layers change: each line stays what it is.

## Drafts with Factory Profile format settings

`DxfProfileInputs::write_named_draft` uses a drawing and flattening result supplied by the caller.
It requires the single-size named R12 request, a millimetre unit, an R12 dialect and a concrete
cut/sew mapping. A profile that offers centimetres for an open unit is refused with the exact field
and a request for a human observation. A recorded centimetre value also refuses because this writer
serializes in millimetres.

A profile that records millimetres as an assumption and selects sew-as-cut as a preference produces
a draft with the sew boundary on `CUT`. Its piece labels mark it as unapproved, say which boundary is
on `CUT` and show when the profile uses assumptions and preferences. The record's `factory_format`
section preserves the profile ID and versions, the three values, their dispositions and provenance.
The [session command](command-line.md) prepares the drawing before calling the writer. It also
records the remaining scoped scalar selections in `factory_candidate_fields`, such as the cutting
width that passed, with their policy and provenance.

If the drawing has notches and the profile's `notch_geometry` is open, the draft omits their
strokes and labels the omission. The companion's `factory_unresolved_fields` section names the
field, the human resolution path, and the affected piece and size counts. An offered V shape or
depth stays in the profile. This omission leaves the cut boundary and its notch anchor vertices
in place. An explicit `blocks_all` effect with affected notches refuses the draft. A drawing without
notches has no dependency on that field.

A profile that records a `slit` draws each stroke from its authored anchor along its authored
direction. The draft uses the profile's `depth_mm`, rounded to whole micrometres. For example,
a profile depth of 6.25 mm changes the reference skirt's 5 mm strokes to 6.25 mm. The draft's record
keeps the selected geometry and its provenance. Unavailable geometry and marks without a
direction return field-linked refusals.

A `V` uses the recorded `depth_mm` and explicit `width_mm`. The named draft places two mouth
points across the authored direction, centred on the anchor, and draws both arms to the inward tip.
For example, 4 mm width and 6.25 mm depth give a 4 mm opening and a tip 6.25 mm from its centre.
The companion retains both dimensions. A profile containing only the legacy sample value needs a
width observation before it can draw a V.

A [bound cut notch](command-line.md#drafting-a-garment) uses the declarations named by its
logical roles. Set `factory_profile.notch_context` to `sample` or `production` when the
draft includes that cut contour. A single draft can carry a V with 5 mm depth and
4 mm width for an authored mark and a 2 mm depth and 3 mm width for a bound sample mark.
The named `NOTCH` layer carries both strokes at true size.

Each bound mark's used fields and affected pieces appear in `factory_logical_notches`.
The draft omits an open bound mark with an on-piece notice and retains other marks whose
settings are ready. A blocking field refuses both files. Job layers can apply to the used
`notch_geometry`, `sample_notch_geometry` or `notch_encoding` declarations. For example,
a job preference and a tool restriction can select a 6.25 mm sample depth from a factory
preference for 2 mm. The draft records the selected source. Production dimensions ignore
that sample declaration. A layer can also apply when an active target rule reads its field.

When `seam_allowance_policy` is open, the draft omits the cut boundary and the notch strokes
anchored to it. It keeps the sew boundary on its selected layer and retains drills. The draft's
format record leaves the allowance axis unresolved and lists the pieces affected. An offered
policy stays in the profile. A `blocks_all` allowance effect refuses the draft.
The allowance record accounts for the missing cut notches. The omitted strokes have no
notch-geometry dependency, so an open notch observation has no effect on that draft.
Cutting width and knife radius are also outside this draft's geometry checks. An active
profile rule can still require one of those values.

A resolved `included` policy carries the authored cut boundary. With `excluded`, the receiver
generates the allowance downstream. The file carries the sew boundary on `CUT` and omits the cut
boundary and its notch strokes. The companion records `generated_downstream` and the selected
profile field. The declared mapping must let the writer put the sew boundary on `CUT`. For example,
the session can retry a preference for cut-as-cut and use sew-as-cut, retaining the original choice
as `preferred_value`. A fixed conflicting mapping returns a field-linked refusal. A downstream
draft has no dependency on the shape of the omitted cut notches.

Width and knife limits check the contour selected by the allowance policy after material
compensation. The downstream draft checks the sew contour and its source bends. For example,
an 11 mm limit admits a 10 mm net panel even if its drafted allowance would make the panel
11.99 mm wide. A 5.5 mm minimum still refuses a 5 mm net bend. With included allowance,
the checks follow the allowance-bearing boundary regardless of its DXF layer.

The writer applies notch layers after the candidate's allowance is selected. If the draft
writes cut marks, the selected shape and its dimensions appear in the companion along
with their source. When a candidate generates allowance downstream, its companion retains
the other layer decisions and omits the unused notch layer.

When `shrinkage_xy_pct` is open, each piece is labelled as uncompensated. The companion
records the `post_grade_pre_export` stage, observation needed and affected pieces. For
example, a profile can offer `[2, 1]` with `ask_human`. The two percentages stay in the
profile while the draft carries the original coordinates. An explicit `blocks_all` effect
refuses both files.

A recorded pair compensates the already drafted geometry about the drawing's origin. Each
coordinate is multiplied by `100 / (100 - p)` for that axis and rounded to the nearest
micrometre, with ties away from zero. A positive measured shrinkage enlarges the cut
dimensions. A negative percentage represents expansion and reduces the cut dimensions.
For example, `[2, -1]` moves an exported point at `(98 mm, 101 mm)` to `(100 mm, 100 mm)`.
The session drawing keeps the original point. The companion retains both exact percentages,
their provenance and the stage. Each piece carries a compensation label.
When composition selects a compatible pair, the same transformation uses the selected pair.

The draft moves both boundaries, the grainline, the internal lines, marks, and label anchors.
Profile-specified slit and V dimensions are drawn at their physical size from the compensated
anchors. The named exporter checks the rounded boundaries, the scaled flattening deviation
and any selected cutting width before staging the files. A percentage of 100 or more makes
that axis impossible to compensate.

The session export checks the retained source bends with the same compensation. Equal axis
factors scale the retained radius directly. For example, 20% shrinkage in both directions
makes a 5 mm bend reach 6.25 mm, which passes a 6 mm minimum. Unequal factors use conservative
radius bounds based on the possible tangent directions. If the bounds straddle the minimum,
the draft refuses and reports both bounds and the selected knife radius.

## The record

Every file comes with a record, as canonical text: the target, all six axes, the unit, the flattening bound and what was reached, the writer, the Design and its revision, and the approval state. Without it, a dispute over a file is about memory.

It also states what these layers lose. `CUT` cannot tell turn points from curve points, and `DRAW`
merges the alternate boundary and grainline. The interchange registry includes additional layer
names for other carriages, such as `REF` for base-plus-rules.

The file and the record hold no date, machine name or time.

## When it refuses

| Refusal | Meaning |
| --- | --- |
| `BadBlockName` | A piece's name or size holds a character a block name cannot |
| `DuplicateBlock` | Two pieces would share one block name |
| `NotClosed` | A closed line has fewer than three points |
| `TessellationBound` | The curves were flattened past the target's bound, so shipping them would ship coarser geometry than it declares |
| `BadLabel` | A label holds a line break or a control character |

## Limits

- **Arcs are not carried yet.** The interchange chapter says an arc travels as a bulge. A drawn piece holds polylines, so the first arc in a real piece has to come with that change.
- **Bézier curves are flattened by the time they reach this.** The record publishes the bound and what was reached, and the caller supplies both.

## How it is checked

Run `cargo test -p sc-artifacts --test dxf`. A reader written in the test, sharing no code with the writer, requires the blocks, the layers and every coordinate to read back exactly, nothing outside the written set, and a swap of line semantics to move only those two lines.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `write_dxf` | Writes a pattern as this target, with its record |
| `DxfProfileInputs::write_named_draft` | Writes an unapproved R12 draft with bound format settings |
| `factory_format` | The selected profile and the format fields used by the draft |
| `factory_composition` | Layer decisions for the fields composed for this named draft |
| `factory_candidate_fields` | Other scalar fields and values used to check the session's candidate |
| `factory_unresolved_fields` | Open dependencies and their visible effect on the draft |
| `factory_logical_notches` | Used roles, decisions and affected pieces for bound marks |
| `shrinkage_xy_pct` | The profile's pair of X and Y material shrinkage percentages |
| `notch_geometry` | The profile field for a notch's physical shape |
| `slit` | A straight notch stroke along the authored direction |
| `V` | Two notch strokes with an explicit transverse width |
| `depth_mm` | The profile's notch depth in millimetres |
| `width_mm` | The profile's notch opening width in millimetres |
| `seam_allowance_policy` | The profile field selecting who adds the allowance |
| `included` | The authored cut boundary carries the allowance |
| `excluded` | The receiver generates the allowance from the sew boundary |
| `generated_downstream` | The format axis for a receiver-generated allowance |
| `preferred_value` | An authored preference that differs from the selected value |
| `blocks_all` | A profile effect that refuses any artifact using the open field |
| `dxf-aama-named` | The target's name in the registry |
| `CUT` | The layer holding the cut boundary |
| `DRAW` | The layer holding the sew line and grainline |
| `REF` | The base-plus-rules layer for grade references |
| `INTCUT` | The layer holding internal lines |
| `NOTCH` | The layer holding notches |
| `DRILL` | The layer holding drill holes |
| `TEXT` | The layer and entity holding label lines |
| `POLYLINE` | A DXF entity: a line through vertices |
| `VERTEX` | A DXF entity: one vertex of a `POLYLINE` |
| `SEQEND` | A DXF entity closing a `POLYLINE` |
| `LINE` | A DXF entity: one straight segment |
| `BLOCK` | A DXF container for one piece |
| `ENDBLK` | Delimits the end of a block |
| `INSERT` | A DXF entity placing a `BLOCK` |
| `LineSemantics` | Which line goes on the `CUT` layer |
| `SewAsCut` | The sew line on `CUT`, and the cut boundary on `DRAW` |
| `BadBlockName` | A refusal: the name cannot name a block |
| `DuplicateBlock` | A refusal: two pieces share one block name |
| `NotClosed` | A refusal: too few points for a closed line |
| `TessellationBound` | A refusal: flattened past the bound |
| `BadLabel` | A refusal: a label is not one plain line |
