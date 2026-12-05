# PDF output

`write_pdf` writes a drawn pattern at true scale for review and printing, on one A0 sheet or tiled across A3 or A4 sheets. Every file has a printed scale square of 100 mm, to check with a ruler. **A drawing is never
rescaled.** A sheet may turn on its side, which changes nothing about scale, and the record says so. A drawing that fits neither way is refused, and tiling it is the way out, because a rescaled print is a pattern nobody drafted, and it would still look right.

**What works today.** The writer, tiling, its record, a reader in the tests, and measurements by two renderers this project did not write. **What does not exist yet:** a print anyone has measured. That is [the printed-square check](interchange-dialects.md), G2's one step that needs a person with a ruler.

```rust
use sc_artifacts::{write_pdf, DrawnPiece, Line, PageLayout, Pattern, PdfError, Sheet};
use sc_geometry::Point;

let p = |x, y| Point::new(x, y).expect("in range");
let piece = |width: i64| DrawnPiece {
    name: "front".to_owned(),
    size: "M".to_owned(),
    quantity: 1,
    cut: vec![p(0, 0), p(width, 0), p(width, 300_000), p(0, 300_000)],
    sew: vec![p(10_000, 10_000), p(width - 10_000, 10_000), p(width - 10_000, 290_000), p(10_000, 290_000)],
    grain: Line { from: p(width / 2, 20_000), to: p(width / 2, 280_000) },
    internal: vec![],
    marks: vec![],
    closures: vec![],
    grade_points: vec![],
    labels: vec![],
};
let pattern = |pieces| Pattern { seams: vec![], repairs: vec![], fits: vec![], pockets: vec![], buttons: vec![],
        style: "skirt".to_owned(), design: "01ARZ3NDEKTSV4RRFFQ69G5FAV".to_owned(), revision: "1".to_owned(), pieces };

let fits = write_pdf(&pattern(vec![piece(200_000)]), PageLayout::Single(Sheet::A0)).expect("fits");
assert_eq!(fits.sheets, 1);

// Two metres does not fit A0. It is refused rather than shrunk, and tiling keeps it at true scale.
let long = pattern(vec![piece(2_000_000)]);
assert!(matches!(write_pdf(&long, PageLayout::Single(Sheet::A0)), Err(PdfError::DoesNotFit { .. })));
let tiled = write_pdf(&long, PageLayout::Tiled { sheet: Sheet::A4, overlap: 10_000 }).expect("tiles");
assert!(tiled.sheets > 5);
```

## What is on the paper

- **The scale square**, 100 mm on each side, labelled, at the drawing's corner. On tiled sheets it is on the first sheet.
- **Each piece**, in name order: the cut boundary in a heavier line, the sew line dashed, the grainline, internal lines, notches and drill marks, with its name, size and cut quantity.
- **On tiled sheets:** registration marks at the printable corners, the sheet's number and its row and column, and the overlap you asked for, so neighbours can be aligned and taped.

The clip extends 0.5 mm past the nominal drawing rectangle to retain the
ink of strokes that lie at its edges. The page origin, registration marks
and tile overlap use the nominal margins.

The automatic piece caption looks for room clear of the outline, grainline
and internal lines. If the caption still needs room, it moves above the piece.
The page layout reserves that space before placing the next piece. A narrow
tab keeps a readable caption and its true-size outline. The fit check uses a
conservative width for the PDF's Helvetica text.
[Helvetica metrics](https://apache.googlesource.com/pdfbox/%2B/2bf3a101fdcc0e4fe23ac9fa77417cedad1f3ae8/pdfbox/src/main/resources/org/apache/pdfbox/resources/afm/Helvetica.afm)

The reference skirt's default A0 export includes the six authored label
lines from its five pieces, including **place on fold at CF**. The focused
check compared the browser and native label previews with text extracted
from the PDF and matched the browser and MCP export bytes. To repeat the
text check, export **PDF A0** from the saved reference skirt, then run
`pdftotext -raw pattern-a0.pdf -` from the directory with the PDF. Select
each piece to compare its **Draft label text** with the corresponding lines.
[Browser piece inspection](browser-capabilities.md#inspect-the-draft-pieces)

## Factory Profile previews

The [pinned preview command](command-line.md#exporting-a-factory-profile-pdf-preview)
uses the chosen profile's drawing units in the scale-square label. A centimetre
profile labels the square as 10 cm per side. A millimetre profile labels it as 100 mm.
Both use the same physical square and the same page scale.

Each page carries an unapproved Factory Profile preview notice. The notice identifies
assumptions and preferences that affected the preview. The companion record names the
profile edition, selected units and the scope of the applicable rules. An open units
field blocks the PDF and companion until a person records the units. A DXF setting
outside the preview's rules stays outside its decisions.

When the profile includes allowance in the contour, the preview draws the authored
cut line. With downstream allowance, it draws the net boundary
once, with a solid stroke, and leaves off the cut notches. Each page tells the reader
that allowance is added downstream.

An open allowance normally leaves the dashed sew line, grain, internal lines, and
drills. Each page carries a **CUT CONTOUR OPEN** notice. The companion identifies
each affected piece and counts the omitted cut marks there. An offered default
stays out of the preview. If the profile blocks all artifacts until the allowance
is known, the request produces neither file.

On the cut contour, a saved slit depth or V depth and width control the notch
strokes in physical units. A 6.25 mm deep V with a 4 mm mouth draws two strokes
to the same tip. The page labels an assumed or preferred notch geometry. If the
geometry remains open, the preview keeps the cut outline and drills, leaves off
the cut notches, and marks each page **UNRESOLVED NOTCHES OMITTED**. The companion
counts the affected marks per piece. A notch observation that blocks all artifacts
refuses a preview that would draw those notches. A downstream net preview can
still be drawn.

A [bound cut notch](command-line.md#drafting-a-garment) uses the profile's role
declarations. Supply `factory_profile.notch_context` as `sample` or `production`
when the preview draws the cut contour containing that mark. A profile can draw
a V with 2 mm depth and a 3 mm mouth for sampling, and a 5 mm depth and a 4 mm
mouth for production review. Both outputs are unapproved previews.

Each distinct set of bindings is checked against the pinned edition. The companion's
`factory_logical_notches` field records the context, active roles, decisions and count
per affected piece. A permitted open value omits the corresponding strokes and
adds **UNRESOLVED NOTCHES OMITTED**. A blocking field refuses both files. A
net or sew-line preview omits the bound cut marks with the cut contour, so it
requires no dimension context. In a mixed drawing, the authored marks keep using
the existing `notch_geometry` policy.

With a recorded X/Y shrinkage pair, the preview compensates the retained pattern
geometry before laying out the page. A pair of 20% and −25% multiplies X by 1.25
and Y by 0.8. For example, 80 mm across X and 125 mm along Y each become 100 mm.
The scale square still has 100 mm sides. Profile-specified notches keep their
physical dimensions at the compensated anchors.

Each page adds a material line beneath the drawing, and the companion records
the exact pair and its stage. Open material keeps the authored coordinates and
adds **UNCOMPENSATED MATERIAL SHRINKAGE**. If the profile requires the observation
for all artifacts, the preview produces neither file.

The reference skirt preview was rendered on one landscape A0 page and across 30
A4 tiles. The first and last tiles kept their review notice clear of the drawing
and registration marks. The three test previews retain a 100 mm vector scale square.

The [PDF production check](command-line.md#checking-pdf-inputs-for-production)
runs the same vector layout with a saved profile, production notch dimensions and
production policy. For example, an A4 tiled check records 10 mm of overlap
and a fixed 100 mm scale square. Used allowance and material observations must
be resolved or have a recorded assumption. The check returns an unapproved
record for the selected layout and stages no PDF.

### Fold guides for a release candidate

The full-allowance production check and the prepared PDF use the same fold
guide. The heavy cut line ends at the two outer ends of the fold. The sew
line stops at the fold too. A separate dash-dot guide links the cut ends.
Each page explains the dash-dot guide above the drawing, clear of the
piece captions and the true-scale layout.
For example, a 60 mm vertical fold with 10 mm perpendicular allowances at
both ends can have an 80 mm guide. Compensating that drawing with a −25% Y
shrinkage observation gives a 64 mm guide. The scale square stays 100 mm.

| PDF companion field | Contents |
| --- | --- |
| `fold_guides_um` | Map from piece name to two `[x,y]` endpoints in compensated drawing coordinates, in whole micrometres before page placement. The manifest includes the same map. |

The production check refuses a fold when the sew and cut boundaries cannot
prove one continuous straight run, or a cut notch touches the guide.

### Button and buttonhole marks

The prepared PDF prints an X where the button attaches and a line with a cap
at each buttonhole endpoint. Each page carries a legend. The complete sewing
symbols must fit inside the sew and cut outlines, and the piece caption keeps
clear of them. A release needs one inventoried button per checked placement
when each participating piece has one cut copy.

For example, the recipe can give a 10 mm hole along X. With a profile that
scales X by 1.25, the printed line between the caps measures 12.5 mm. The
notion still records one button and the original 10 mm derived hole length.

| PDF companion field | Contents |
| --- | --- |
| `button_pairs_um` | Map from placement name to `button` and `buttonhole`. |
| `button` | The piece and its attachment point `at`. |
| `buttonhole` | The piece and the directed span from `from` to `to`. |

Coordinates are whole micrometres after any material compensation and before
page placement.

### Centred zipper openings

The prepared PDF shows the opening on each participating piece. Follow the
dotted sewing mark from the filled square to the open square. A page legend
identifies that convention even on the tiled layouts. The cut contour
and cut notches remain separate from the zipper sewing marks.

For example, the declared opening can run 180 mm down each of the reference
skirt's two centre-back pieces. If the profile scales Y by 0.8, the printed
marks span 144 mm each. The inventory still records one zipper and its
180 mm recipe length.

| PDF companion field | Contents |
| --- | --- |
| `zipper_openings_um` | Map from closure name to sides `a` and `b`, each with the piece and directed `from` and `to` points. Points use drawing coordinates in whole micrometres after any compensation and before page placement. |

Preparation refuses a zipper whose marks touch a cut boundary or whose
inventory cannot account for one placed pair.

### Hook and bar marks

The prepared PDF labels the two attachment squares **H** for hook and
**B** for bar. The arrow shows the evaluated direction from each anchor.
For example, the waistband can carry a hook toward the right short end
and a bar toward the left short end. The arrow uses a fixed printable length.
The marks must have separate room on the piece and clear its cut outline.
The automatic piece caption shifts clear of these marks while the attachment
squares stay at their evaluated positions.

| PDF companion field | Contents |
| --- | --- |
| `hook_and_bar_um` | Map from closure name to the two placed components. |
| `hook`, `bar` | The piece, attachment point and direction point for each component. |
| `at_um` | Attachment point in whole micrometres after any compensation and before page placement. |
| `toward_um` | A second point, in the same coordinates, giving the arrow's direction. |

### Checked cut labels

The prepared PDF prints one cut-plan line beneath each piece caption.
For example, the front skirt reads “shell, colorway natural, face up,
place on fold”. Each back piece has its own handedness. A cut plan for
four mirrored copies prints two left and two right.

The caption and its cut-plan line are placed together, clear of the cut
outline and sewing marks. The saved design retains authored
annotations for draft and preview exports.

| PDF companion field | Contents |
| --- | --- |
| `cut_labels` | Map from the piece name to the checked line printed beneath its caption. |

## Precision

Coordinates are written in points to four decimal places, about 0.035 micrometres, computed from whole micrometres without floating point. The record publishes that. A printer has its own error, far larger, which is what the scale square exists to catch.

## The file holds no date

There is no creation date, producer or file identifier, so two runs give one byte string. The record holds the target, the sheet, its orientation, the sheet count, the overlap, the drawing's size, the scale square, the Design and its revision, and the approval state.

## Why this writes its own PDF

Roadmap §7.5 asks to evaluate `pdf-writer` and typst-class libraries over `printpdf` and to record the choice with its measurements. **That evaluation was not measured.** The harness's safety check refused the build that would have fetched them, and that refusal was not worked around. It is now to be measured on the hosted runner before the first language pack, because text that is not ASCII is the one thing this writer cannot do and a library might.

The writer emits PDF lines, built-in Helvetica, pages and a cross-reference table
directly. A non-ASCII label prints as `?`. A third-party PDF writer comparison
remains open.

## How it is checked

Run `cargo test -p sc-artifacts --test pdf`. A reader in the test, sharing no code with the writer, checks the cross-reference table points at each object exactly and each stream's stated length, then measures the scale square and a piece out of the file. It requires two runs to give one byte string, and tiled sheets to shift by exactly their usable width less the overlap.

## Measured by engines nobody here wrote

That reader shares the writer's idea of what a PDF means, so the file also has to come out right from an engine that does not. `bash docs/tasks/artifacts/printed_square/run_printed_square.sh` drafts the reference skirt, renders it with `pdftoppm` and with the CoreGraphics engine in macOS, finds the drawn lines in the pixels, and measures between them. `pdfinfo` reads the sheet counts and page sizes.

| Measured | Wanted | xpdf 4.06 | macOS CoreGraphics | One pixel |
| --- | --- | --- | --- | --- |
| Scale square on A0 | 100 mm | 99.991 | 100.000 | 0.085 |
| Scale square on A3 | 100 mm | 99.991 | 100.000 | 0.042 |
| Scale square on A4 | 100 mm | 99.991 to 100.013 | 100.000 | 0.042 |
| Waistband, cut length, on A0 | 800 mm | 800.015 | 800.013 | 0.085 |
| Waistband, cut width, on A0 | 100 mm | 100.034 | 100.000 | 0.085 |
| Front, hem to waist, on A0 | 660 mm | 660.009 | 660.008 | 0.085 |
| A4 neighbours, sideways over 565 crossings | 180 mm | 180.015 | 180.005 | 0.042 |
| A4 neighbours, upward drift over 240 crossings | 0 mm | 0.010 | 0.008 | 0.042 |

The recorded measurements above are within one pixel. Each new run writes its own readings, renderer versions, and tolerances to `target/printed_square/measured.tsv`. On macOS, the Swift module cache also stays under `target/printed_square/`. The check draws squares of 99 and 100.2 mm and requires both to fail. In earlier controls, scaling the writer by 0.1% or shifting its sheets by 0.3 mm caused the check to fail.

Use a project-local Cargo directory to build and run the check's executable in isolation.

```bash
CARGO_TARGET_DIR=target/renderer-checks bash docs/tasks/artifacts/printed_square/run_printed_square.sh
```

**This measures pixels, not paper.** A printer has its own error, which only a ruler shows, and the units chapter keeps those two checks apart. [Physical evaluation](physical-evaluation.md) says how to measure it. **Hosted Linux has not run it yet.** It installs poppler for that, so it will be a third engine at the next push.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `write_pdf` | Writes a pattern at true scale, with its record |
| `write_pdf_preview` | Writes a true-scale preview with the selected contour, scale legend and page notice |
| `write_pdf_preview_with_logical_notches` | Writes a preview with prepared settings for each bound cut notch |
| `pdf-writer` | A PDF library the roadmap names as a candidate |
| `printpdf` | A PDF library the roadmap names as a candidate |
| `pdftoppm` | A PDF renderer from xpdf or poppler |
| `pdfinfo` | A PDF reader from xpdf or poppler |
| `pdftotext` | Reads the text in a PDF |
