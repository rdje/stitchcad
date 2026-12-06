# Browser capabilities

These are browser checks recorded on the development Mac. Each result names
the browser version and what its test exercised.

## Open a project in the browser app

Run the checkout launcher with Cargo, Python and npm available. Open the
loopback address it prints.

```sh
python3 -I -B scripts/run_browser.py
```

It builds the WebAssembly module and serves a fresh site under
`target/browser_app/`. The default address is `http://127.0.0.1:8766/`.
`--port 0` selects a free port. `--offline` uses the project's Cargo and npm
caches for the WebAssembly module and Fluent interface library.
Stop the server with Ctrl+C.

Choose **Open project folder** and select a saved folder, for example
`target/projects/skirt` from the [desktop chapter's example](native-desktop.md).
The browser reads the selected files into memory. StitchCAD displays the saved
revision, piece count and drawing backend. Resize the page to refit the pattern.
A refused folder leaves the open project available. An undrafted project opens
with its saved revision and a drawing diagnostic. [Directory picker contract](https://wicg.github.io/entries-api/#dom-htmlinputelement-webkitdirectory)

Use the wheel, drag the canvas, or choose **Fit pattern** to change the view.
[Viewport controls and keyboard shortcuts](viewport.md#navigate-a-pattern)

Click a cut line to highlight its edge and see its piece name and length. Use
**Measure in** to switch between millimetres, centimetres and inches.
[Select a cut edge](viewport.md#select-a-cut-edge)

Shift-click near a cut corner to place a marker on its exact vertex.
[Snap to a cut vertex](viewport.md#snap-to-a-cut-vertex)

The pattern shows its authored labels, including cut quantities and fold notes.
[Read draft annotations](viewport.md#read-draft-annotations)

While a project is opening, **Cancel opening** remains available. For example,
open the skirt and then choose a larger project. Cancel that opening to keep the
skirt and its saved revision available for drawing, saving and export. The
browser reads and evaluates the new project in a separate worker. The worker
becomes the active project only after opening succeeds. The same control works
when opening an image file or a browser copy. Saves and exports run to completion.

Chrome 158.0.8127.91 canceled a pending folder open with an 8 MiB attachment.
The original skirt kept its five pieces and revision `1`, and the browser saved
it again before opening another project.

Use [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization) to expand
the browser's open, save and cancel controls and project headings. For
example, cancel a pending open to see the expanded cancellation message while
the saved revision and file name still describe the previously opened project.

## Inspect the draft pieces

Open the reference skirt and choose **Piece list**. The panel shows the
saved draft's piece names, sizes and cut quantities. Edit the source draft
and reopen the project to update the panel's read-only values. For example,
`skirt_front` shows size M and a cut quantity of one. Choose its name to highlight the
entire cut outline in amber. The viewport names the selected piece. Tab to
a piece name and press **Enter** or **Space** to select it with the keyboard.
Use **Piece list** again to hide the panel and give the canvas more room.

The outline stays highlighted as you pan, zoom or fit the pattern. Click open
space to clear it. A cut-edge or vertex selection marks the corresponding row
in the list. Piece selection leaves the drawing, revision and project files
intact. Read **Draft label text** below the rows for the selected piece. For
`skirt_front`, the reference draft says **shell** and has a separate **place
on fold at CF** line. Scroll inside the panel when the preview is below the visible
rows. The draft also supplies the canvas annotations. The default **PDF A0** export
includes the six authored lines from the reference skirt preview. An
undrafted project clears the list and preview. A refused open retains both.
[Canvas annotations](viewport.md#read-draft-annotations) · [Printed labels](pdf-output.md#what-is-on-the-paper)

When a saved draft opens with a drawing diagnostic, **Piece list** shows
**Authored draft pieces** in saved order. The panel names the project and
revision. For example, `skirt_back_left` names `skirt_back_right` as its
mirror source and shows size M and a cut quantity of one. Outline selection
and draft export are available when the drawing is ready.
[Saved draft inspection](api-and-mcp.md#inspect-a-saved-draft)

Read **Cut instructions** below the draft label when the source project has
checked declarations. For example, a panel can show **Face up** and **On
place_fold**, while a separate paired piece shows **Cut flat** and its
handedness. The panel also shows the declared label fabric and colorway. The
reference skirt has fold label text and reports its cut instructions as
undeclared. If the named fold edge cannot be found, the browser keeps the drawing
available and shows the cut-plan diagnostic.

When the saved structural model contains named cut copies, **Cut
instructions** shows each copy's name and orientation for the selected
piece. For example, a two-copy panel can show **first cloth · Authored**
and **second cloth · Reflected**. The browser reads the copy list from
the inspected revision. The authored fallback shows those same names
when the validated copies are available.

**Material assignment** shows the material name, exact revision and source
for the selected piece. A panel assigned to **Main cloth** shows revision
**7** and the source identifier. A facing with an open assignment can show
**choose facing cloth**. Pieces without an assignment show that it is open.
The section reads the saved material declarations. **Label fabric** under
**Cut instructions** describes the wording for the printed label. [Material declarations](command-line.md#previewing-the-release-manifest)

With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the list,
its headings and cut instructions such as **Face up** expand. The declared
fold name **place_fold**, fabric name, material revision and draft label text
retain their authored values.

The release WebAssembly build returned all five rows through the product
worker for the revision `1` skirt. The focused check exercised outline and
edge selection through the page code and verified identical saved bytes. The
G5 live browser interaction check remains open.

**Assembly layer** below the rows shows the selected piece's ordering index.
An inner panel and its mirrored facing can both show −2, with an explicit 0
on the lining. **Unspecified** means the piece has no declared or inherited
layer. [Drafting a garment](command-line.md#drafting-a-garment)

## Inspect the grading size set

Open the reference skirt and choose **Grading**. The panel shows **Base
size M** and the saved order **XS, S, M, L, XL**. This view reads the draft
before either grading path runs. Choose **Piece list** to return to the piece
details. A draft without a declared set shows that the sizes are open. If a
declared size contains an invalid input override, the panel describes it and
the sample drawing stays available. [Grading size sets](grading.md#a-size-set)

With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the
grading controls and operation notices expand. For example, **Regenerate
from recipe** expands while the sizes still read **XS, S, M, L, XL**.

## Regenerate sizes from the recipe

Choose **Regenerate from recipe** in the reference skirt's Grading panel.
The engine evaluates XS, S, M, L and XL in that order. Expand a size to see
its canonical SHA-256 digest and each seam's finding. A seam can match,
have declared ease or show a defect. The result names the revision that
ran. If a size cannot be drawn, the message names it and gives the reason.

The canvas keeps showing the sample. This run writes no project files.
Opening another project clears the recipe results. A refused open keeps
the previous project and its results. [Recipe regeneration](grading.md#regenerating)

## Grade with rules and compare the paths

Open the reference skirt and choose **Grading**, then **Grade with rules**.
The engine derives the rules from the recipe's size runs and rebuilds the
family from the base. The comparison shows 275 quantities checked and 16
findings beyond tolerance. Open **Tolerances** for the bounds and expand
**Findings beyond tolerance** to see a size, quantity, difference, class and
owner. For example, the XS left back waist seam differs by −779 µm in the seam class.

Each rebuilt size lists its digest, seam findings and any fixed-contour
conflicts. The canvas keeps the sample and the operation writes no files.
Run **Regenerate from recipe** again to return to the recipe report.
[Comparing the two paths](grading.md#comparing-the-two-paths)

## Check the smallest and largest sizes

Open the reference skirt and choose **Grading**, then **Check extreme
sizes**. The report lists XS and XL. Expand either one to see each check's
verdict, class and detail. For this skirt, both end sizes fail the seam
ease check. A missing limit appears as **No limit declared**.

With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the
grading results expand their headings, summaries and verdicts. For example,
the comparison shows the XS waist difference as **-779 µm**, and
the smallest-size report names the reader supplied by the engine.

The report names StitchCAD as the reader of the `.rul` data it generated.
The comparison also shows differences against recipe regeneration. The
canvas keeps the sample and the check writes no project files.
[Extreme-size checks](grading.md#the-two-ends-of-the-set)

## Export a graded set

Open the reference skirt and choose **Grading**. Select a **Graded DXF
mode**, choose **Prepare graded export**, and download the files listed
below the button. Keep each DXF, its rule file when present, and their
records together.

The expanded preview also changes the wording of the export choices and
download labels. An all-contours export keeps its file name
`graded-all_contours.dxf` and the matching record.

| Choice | Files |
| --- | --- |
| **Named layers + rule file (R12)** | `graded-base_plus_rules.dxf`, `graded-base_plus_rules.rul` and both records |
| **Numbered layers + rule file (R13)** | `graded-embedded_rules.dxf`, `graded-embedded_rules.rul` and both records |
| **All size contours (R13)** | `graded-all_contours.dxf` and its record |

For the numbered rule mode the DXF holds the grade-point identifiers and
the accompanying rule file holds the deltas. All three use the sew line
for grading and leave allowance generation to the receiver. The records
state the losses and the current receiver evidence.

Preparing an export adds its files to the open project image under
`exports/`. Use **Save project image** to keep those files with the project.
The canvas keeps showing the base and the originally opened folder stays
untouched. If a rule mode refuses a size label such as `XS Petite`, the
panel offers no files for that attempt. [The three grading modes](grading.md#the-three-modes)

## Preview a Factory Profile

Open a saved project and choose **Factory Profile**. The form asks for
a profile name, its edition and the receiving software, followed by the four named
DXF questions. Choose an answer for each field or **I don’t know yet**
when the factory has yet to confirm it.

For example, enter `cutting-room`, edition `1.0.0`, maker **Example**,
software **CAD** and receiver version `13.x`. Choose **Millimetres**,
**Release 12**, **The cut boundary** and **I don’t know yet** for seam
allowance. **Preview profile** shows the first three as requirements and
the open allowance as **Blocks release**. A refused answer shows a
diagnostic at its field. The preview leaves the open project image intact.

Changing an answer clears the preview until you run it again. Opening
another project clears the form, and a refused open keeps its current
answers. [How the guided preview is built](factory-profiles.md#preview-guided-answers)

### Save the reviewed edition

After reviewing the profile, choose **Save reviewed edition**. StitchCAD
adds it to the current project image and shows its path. For example,
`cutting-room` at edition `1.0.0` is saved as
`profiles/cutting-room/1.0.0.json`. Use **Save project image** to download
the updated project or **Save browser copy** when that option is available.

Change the edition before saving different answers for the same profile.
For example, after `1.0.0`, change the answers and preview `1.1.0`. Saving
preserves the prior edition. A version conflict preserves the current
project and reports how to correct the edition.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
the setup actions and progress messages expand. The questions, choices
and diagnostic text come from the engine’s Factory Profile catalogue.
For example, saving the reviewed cutting-room edition still shows its
exact path in the project image.

### View a saved edition

In the **Factory Profile** panel, choose **Saved editions**. Select
`cutting-room · 1.0.0` and choose **View edition** to inspect the receiver
and the values the project holds. Numbers keep their exact stored digits.
If the seam allowance is still open,
the review shows **I don’t know yet** and **Blocks release**. This view
keeps your answers in the setup form and leaves the project image intact.

The list refreshes when you open it or save another edition while it is
expanded. Selecting another edition clears the previous view. If the
project contains an unreadable edition, its path and reason appear beside
the other choices. The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the controls and reading status. For example, the list still places
edition 1.10.0 after 1.2.0 and shows each version in full. The review
also expands labels such as **Allowed values** and **Rules in order**.
The exact values, evidence IDs and saved rule order remain visible.
[How editions are checked](factory-profiles.md#find-a-private-edition)

Choose **Uncertainty and evidence** to inspect saved values and the
observations behind each badge. Open **Format inputs** to check the
required settings for an accepted target and stage before exporting.
[Format check example](factory-profiles.md#check-format-inputs-in-the-browser)

### Preview a change to a saved parameter

After you use **View edition**, choose **Edit parameters**. The form
handles enumerations, Boolean answers and exact numeric fields. Choose
a field under **Saved fields** and enter the next edition
number, then choose its state and enter the value the form requests.

For example, view `cutting-room · 1.0.0`, select **Drawing units**,
enter `1.1.0` and choose **Known** and **Centimetres**. **Preview change**
shows the proposed edition and the discrete constraint result for each
target. If an authored DXF rule still requires millimetres, the result
shows the conflict and its explanation. The saved edition keeps its
original values.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
the editor expands **Saved fields**, **Answer state** and the review
actions. The centimetre value, edition numbers and constraint results
are the same. Editing the form again clears the reviewed save until you
preview the new inputs.

For an unknown answer, leave the offered default blank or choose one
and set an explicit artifact effect if needed. If a cited observation
no longer matches the proposed value, the preview refuses the change.
Review the reference in the saved edition, then use **Clear this field’s
evidence references for the proposed edition** if the old evidence no
longer applies. The original observation stays in the project.
Previewing leaves the open project image and guided setup intact.
[Typed preview contract](factory-profiles.md#preview-a-parameter-change)

The expanded-text preview also expands **Offered default**, **Artifact
effect**, **Source of preference** and the evidence checkbox. For
example, choose **Unknown** and **Blocks all artifacts** for an open
drawing-units answer. The preview keeps the chosen default and the
artifact effect. A preference records the source you enter with the
selected value.

### Add a parameter

In **Edit parameters**, choose a field under **Add a field**. It starts
as **Unknown**. For example, choose **Maximum cutting width**, enter
the next edition number and choose **Known**, then enter `1500.25` for
a width of 1500.25 mm. **Preview change** includes the new field and
leaves the selected edition intact. You can also keep the answer open
and record an artifact effect. For a new enumeration, the editor uses
the registered choices for that field.

### Edit allowed values

For a field such as **DXF version**, **Allowed values** lists the
choices in the order StitchCAD tries them. Use **Earlier** or **Later**
to change that order. Use **Remove** to exclude a choice. To restore
it, select it below the list and choose **Add**. Keep at least one
choice for an enumeration.

For example, move **Release 2000** before **Release 13**, then preview
the change to see the new order. The current DXF answer keeps its
value while it remains allowed. If you remove the current answer,
choose another before previewing a **Known** field.

The expanded-text preview expands the ordered list controls and their
accessible names, for example **Move Release 2000 earlier**. Moving
a value places focus on the moved row. The registered value and its
position in solver order are carried into the reviewed edition.

For a Boolean such as **Line on the cut layer**, select **Restrict
allowed values** to narrow or order the choices. Clear the checkbox
to allow either value. For example, you can allow **The cut boundary**
and keep the answer **Unknown**. Setting an allowed value leaves the
answer open. [Profile parameters and solver order](factory-profiles.md#a-parameter)

### List allowed numbers

For **Maximum cutting width** or **Minimum knife radius**, select
**Restrict allowed values** to enter a list of exact positive numbers.
If you already entered an answer or offered default, it starts the list.
Enter another number under **Allowed values** and choose **Add**. For
example, a cutting room with two usable widths may list `1500.25` and
`1650.125` mm. Use **Earlier** or **Later** to change the order.

Choose **Solver choice** to let StitchCAD search the list. For **Known**,
select the observed number from the list. For **Unknown**, you can
offer a listed default while keeping the answer open. **Preview change**
checks that the list is nonempty and the numbers are distinct. Clear
**Restrict allowed values** to go back to entering a single number.
[Exact profile values](factory-profiles.md#a-parameter)

### Edit notch geometry

In **Edit parameters**, choose **Production notch** or **Sample notch**.
For example, set a production notch to **Known**, choose **V-shaped
notch**, enter `3.125` for **Depth (mm)** and `1.25` for **Width (mm)**.
Enter `2.125` for the required **Sample value (mm)**.
StitchCAD stores that value with the notch. Sample-room exports use
**Depth (mm)** from **Sample notch** when it supplies the geometry.

You can leave width empty in a profile. A drawn V requires width when
preparing a named DXF draft. For an **Unknown** notch, leave the shape
and dimensions blank or fill in a complete offered default. The answer
stays open with the artifact effect you choose.
[Notch fields and writer behavior](factory-profiles.md#a-parameter)

The expanded-text preview expands the shape prompt, dimension labels
and sample-value hint. The millimetre symbol and registered notch
codes stay exact. Production and sample settings save independently.

### Edit material shrinkage

In **Edit parameters**, choose **Material shrinkage**. For example,
choose **Known**, enter `2.125` for **X shrinkage (%)** and `-1.375`
for **Y shrinkage (%)**, then choose **Preview change**. The edition
keeps the signed percentages in X, Y order. StitchCAD applies them
after grading and before export.
Expanded text keeps the X and Y axis labels and percent symbol readable.

For **Unknown**, leave both default inputs empty or supply both X and Y.
You can set an artifact effect while the measurement is open.
[Material compensation in a Factory Profile](factory-profiles.md#a-parameter)

### Assign plotter pens

In **Edit parameters**, choose **Plotter pens** and **Known**. For
example, enter `3` for **Cut** and `6` for **Draw**, then choose
**Preview change**. Enter at least one positive whole number. Leave
any unused function blank.

For **Unknown**, leave every function blank or fill in the assignments
you want to offer as a default. The answer stays open and you can
record an artifact effect. Saving the reviewed change stores the
assignments in the new profile edition.
[Plotter pen maps and HPGL output](factory-profiles.md#a-parameter)

### Save the reviewed change

After reviewing the proposed values and constraint results, choose
**Save reviewed change**. The list refreshes to include the exact new
edition. For the drawing-units example, view `cutting-room · 1.1.0` to
see **Centimetres** and `cutting-room · 1.0.0` to see **Millimetres**.
If you change an input after previewing, preview again to enable saving.

Use **Save project image** and **Download project image** to carry both
editions to another session or device.

### Edit accepted targets

In **Saved editions**, view the profile edition you want to revise.
Choose **Edit accepted targets**, enter the next edition number, and
select the formats this receiver accepts. For example, keep
**Named-layer DXF** and add **HPGL plotter draft**, then choose
**Preview change**. Review the accepted targets and their constraint
checks before choosing **Save reviewed change**.

The expanded-text preview expands the editor labels and review actions.
The format names come from StitchCAD’s registered targets, and selecting
them keeps the same target IDs in the proposed edition.

If a rule names a target you remove, the preview identifies its scope.
Retain the target or revise the rule before removing it. Saving keeps
the exact reviewed edition and its earlier editions. Use **Download
project image** after saving the project image to carry the changes
to another session. [Accepted-target preview contract](factory-profiles.md#preview-accepted-artifact-targets)

### Reorder or remove saved rules

In **Saved editions**, view an edition with rules and choose **Edit saved
rules**. The list shows each rule's name and explanation. Enter the next
edition number. For example, use **Move earlier** to put the DXF version
rule before the drawing units rule, or uncheck a rule the new edition
should omit. You can uncheck every rule to make an edition with no rules.

In expanded text, the move controls expand and their accessible names
include the rule ID. When a rule reaches the first position, focus moves
to **Move later** on the same row. The listed rule IDs and explanations
remain readable alongside the expanded controls.

Choose **Preview change** and review the resulting order and constraint
checks. **Save reviewed change** saves the exact retained rules, including
their conditions and sources, in the new edition. The base edition stays
available. Save and download the project image to reopen both editions.
[Saved rule preview contract](factory-profiles.md#reorder-saved-rules-by-id)

### Add a choice rule

View a saved edition and choose **Add a rule**. Enter the next edition,
a short rule name and where the requirement came from. Choose a saved
field, its required value and whether the rule applies to the whole
profile or to one accepted target. For example, name the rule
`keep-cut-line`, choose **Line on the cut layer** and **The cut boundary**,
and scope it to **Named-layer DXF**.

Choose **Preview change** to read the new rule, the retained rules and the
constraint checks. If this conflicts with a saved requirement, review the
reported conflict. **Save reviewed change** keeps the exact proposed
edition. The earlier editions remain available in the project image.
[Guided rule preview contract](factory-profiles.md#preview-a-guided-choice-requirement)

In expanded text, the **Required value**, **Applies to** and **Source**
labels expand. The registered value and target, and the source you enter,
carry into the new rule.

### Add a length rule

In **Add a rule**, choose **Maximum cutting width** or **Minimum knife
radius** if it is declared in the edition. Choose **At most** or **At
least** and enter the limit in millimetres. For example, choose **At
most**, enter `1500.25`, and apply it to **Named-layer DXF**. Give the
rule a name and a source.

The expanded-text preview also expands the comparison labels. The
millimetre symbol stays readable, and the limit retains the digits you
enter.

**Preview change** shows the exact limit and reports any conflict with
the saved profile. **Save reviewed change** adds the rule to the new
edition. [Length limit contract](factory-profiles.md#preview-a-guided-length-limit)

The expanded-text preview also expands constraint verdicts. For example,
a width above the saved value appears as **Constraint conflict** when
you require **At least** that width. The explanation keeps the exact
numbers and the verdict identifies the checked target or profile.

## Save and reopen a project image

With a project open, choose **Save project image** and then **Download project
image**. For example, the reference skirt folder gives you `skirt.stitchcad.json`.
For checkout work, save it under `target/projects/` on the checkout volume.
The image includes the current saved revision, authored project files and any
drafts and records already written into that project. You can save an undrafted
project too. The originally chosen folder stays untouched.

In a new tab or browser session, use **Open project image** to select the file.
The app restores its revision and redraws its pieces, or shows the saved revision
with a drawing diagnostic if the project is undrafted. A refused image leaves
the previously opened project available.

Chrome 158.0.8127.91 reopened the downloaded skirt at revision `1` after a page
reload. It showed all five pieces, and all seven files in the image matched the
native project bytes. It also reopened an undrafted image at revision `0` and
kept the open skirt when an image contained invalid UTF-8.

## Save a browser copy

Pass the installed Chrome or Chromium executable to the launcher. For example,
when `google-chrome` is on your command search path, run:

```sh
python3 -I -B scripts/run_browser.py --chrome google-chrome
```

Open the reference skirt and choose **Save browser copy**. This saves one copy
for this checkout and port. Saving another project replaces that copy. Close
Chrome, run the same command again, then choose **Open browser copy** to restore
the saved revision. Use the same port on each launch. The managed profile, its
IndexedDB files and its cache live under `target/browser_app/managed/8766/` at
the default port. [Chrome profile directory](https://chromium.googlesource.com/chromium/src/+/main/docs/user_data_dir.md)

The app reports a save after the IndexedDB transaction completes. The same
project can also be saved as an image file. Opening the plain loopback URL in
your usual browser gives you the file workflow. The local server instructs the
browser to skip HTTP asset caching. [IndexedDB transactions](https://w3c.github.io/IndexedDB/#transaction-construct)

Chrome 158.0.8127.91 reopened the revision `1` skirt from a second browser
process. It restored five pieces and the same seven project files. A write
aborted in the first process left the earlier copy available. Quota and
eviction checks belong to the supported-browser matrix.

## Download a draft

With a drafted project open, choose **Draft format** and **Prepare export**.
For example, choose **PDF A4 tiled** to prepare a true-scale print in several
sheets. Use the resulting **Download** link to save the file. DXF and PDF
also offer a **Download record** link for the companion JSON. Keep that file
with the draft when you need its provenance. The unprofiled DXF uses the
named cut contours from the current drawing.
[PDF printing](pdf-output.md) · [DXF output](dxf-output.md)

With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the
draft format choices, Factory Profile settings and download messages expand.
For example, the HPGL roll-width message expands while the file name still
records a width of **2000125** micrometres as **2000125um**.

Chrome 158.0.8127.91 downloaded pattern JSON, DXF, and A0, tiled A3 and tiled A4
PDFs from revision `1`. All five drafts and the four records matched a native
CLI export byte for byte. Opening an undrafted project hid the previous links
and disabled export preparation.

### Export a Factory Profile DXF draft

With a drafted project open, choose **Factory Profile DXF** under
**Draft format**. Select a saved edition that accepts named-layer DXF.
For example, choose `cut-scope · 1.0.0` and select **Prepare export**.
The saved units, dialect and cut/sew mapping govern the output. If the
profile specifies a cutting width or knife radius, the writer checks the
contour it will write. A blocking field produces a diagnostic in the
status area. A permitted draft offers the DXF and its JSON record.

For a cut contour with bound notches, choose **Sample** or **Production**
under **Notch dimensions**. The production option selects the notch
dimensions and the draft remains unapproved. For `cut-scope · 1.0.0` with
sample dimensions, the files are `exports/factory/cut-scope/1.0.0-sample.dxf`
and its adjacent record. Either existing file protects the destination.
Select **Replace the existing draft** to replace those outputs. The saved
profile and draft drawing retain their original bytes.
[Factory Profile DXF rules](dxf-output.md)

### Export a Factory Profile HPGL draft

Choose **Factory Profile HPGL**, select a saved edition that accepts HPGL
and enter the plotter’s **Usable roll width (mm)**. For example, enter
`2000.125` for a width of 2,000,125 micrometres. The field accepts up to
three decimal places. Pick the notch dimensions for a cut contour with
bound notches, then choose **Prepare export**.

The writer checks the roll fit and the selected edition’s pen assignments
and policy. An open pen map still blocks the plot when it offers a default.
A draft that passes offers the plot and its companion through the download
links. For `plotter · 1.0.0` and a `2000.125` mm roll, the plot goes to
`exports/factory/plotter/1.0.0-2000125um.plt`. Changing the edition, notch
dimensions or roll width clears the previous downloads. Either occupied
output requires you to select **Replace the existing draft**.
[Factory Profile HPGL rules](command-line.md#exporting-a-factory-profile-hpgl-draft)

### Export a Factory Profile PDF preview

Choose **Factory Profile PDF**, select a saved edition that accepts PDF
and choose **A0**, **A0 tiled**, **A3 tiled** or **A4 tiled** under **Paper
layout**. For example, choose `paper-review · 1.1.0` and **A4 tiled**.
Choose the notch dimensions if the cut contour has bound notches, then
select **Prepare export**.

The preview and its record are unapproved. The saved units determine
whether the scale square reads 100 mm or 10 cm. Both represent the same
physical size, and the pattern prints at true scale. Print at actual size
and measure the square before using the pattern. An open units field
blocks both outputs even when the edition offers a default.

Choose **Download** and **Download record** to keep both files. The A4
tiled example writes `exports/factory/paper-review/1.1.0-a4-tiled.pdf`
and the adjacent record. Changing the edition, notch dimensions or paper
layout clears the links to the previous files.
[Factory Profile PDF and printing rules](pdf-output.md#factory-profile-previews)

### Check a draft’s production inputs

With a drafted project open, select **Factory Profile DXF**, **Factory
Profile HPGL** or **Factory Profile PDF** and choose a saved edition.
For HPGL, give the usable roll width. For PDF, choose the paper layout.
Select **Check production inputs** to evaluate the current drawing and
the inputs that the selected writer will use. Bound notches use the
production dimensions, including when the draft form has **Sample** selected.

While the check is running, choose **Cancel production check** to stop
its worker. The open drawing, selected edition and writer settings stay
available. For example, cancel an HPGL check and start it again with a
different roll width. A canceled run returns focus to the button that
started it and leaves no report to review.

For example, the named DXF check can select 111 mm after rejecting a
100 mm cutting-width choice. A used shrinkage field without a value
blocks the check and identifies the field. The checked result remains
unapproved. Open **Artifact digests** for the saved profile and the
two proposed output digests and sizes. The check creates neither file.
Changing the edition or writer settings clears the result.
[Production policy and approval](release-contract.md)

### Preview a production manifest

Choose the same format, saved Factory Profile edition and writer settings
as for a production check. Select **Preview production manifest** to review
the current drawing's release scope. The preview shows the design revision,
file digests and open production dependencies with their sources.

For example, a drawing with no declared ease set lists `inputs.ease_set`
as a release blocker owned by the shown design revision. An assumed shrinkage
pair identifies the saved edition responsible for the value. Open **All manifest
fields** to inspect the nine fields, including the cutting plan, sizes and
approval binding. Package completeness stays pending, and the preview writes
no files. **Cancel manifest preview** stops the worker and keeps the open
project available.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
both production review actions expand their progress, cancellation and
result messages. For example, the manifest labels expand while the
proposed file sizes, digests and raw manifest fields retain their values.
[Manifest fields and release scope](release-contract.md#2-the-manifest-field-by-field)

### Prepare a release candidate

Select **Prepare release candidate** with a complete draft, a saved
Factory Profile edition and the writer settings. For example, choose
**Factory Profile PDF** with **A4 tiled** after reviewing the manifest.
The production writer must produce the same bytes twice and pass the
package completeness checks. An open ease set blocks preparation and the
result identifies the unresolved sources.

A successful result shows the unapproved candidate identity and its
manifest path. The manifest, artifact and companion are saved together
in the open project image under `release-candidates/<sha256>/`.
Use the candidate download links to keep the manifest and both files
separately. For example, keep `manifest.json` beside the `artifacts/`
folder and put `pattern.pdf` and `pattern.pdf.record.json` inside it.
StitchCAD checks the canonical manifest bytes and identity, file inventory,
sizes and digests before making the links available.

Choose **Save project image** and download the image to keep the package,
or use **Save browser copy** when that control is available. Repeating
the same preparation reuses the exact candidate. Existing conflicting
files block preparation.
[Candidate identity and approval](release-contract.md#3-identity-approval-and-stale-ification)

### Combine release targets

Set a format, saved edition and writer settings, then choose
**Add to release candidate**. For example, add **Factory Profile HPGL**
with a 320 mm usable roll, then **Factory Profile PDF** with **A4 tiled**.
The list keeps each selection and its order. It can hold one request per
target. **Update candidate target** replaces that target's settings in
place. Remove a target and add it again to move it to the end.

Choose **Prepare selected targets** to check and save all selected
files in one candidate with one manifest. A blocked target leaves the
whole candidate unsaved. On success the verified download links include
the manifest, each artifact and each companion.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
target actions, result messages and download labels expand. For example,
the link for `artifacts/pattern.plt` keeps that path and downloads the same
verified bytes. The preview also keeps the candidate identity and each
selected edition visible.
[Combined candidate requirements](release-contract.md#3-identity-approval-and-stale-ification)

### Preview a quote pack

Open a drafted project and choose **Preview quote pack**. The report names
the design revision and shows the style ID, issue version and date when
declared. Expand **Piece inventory** for the material and cut count of each
piece. A front panel with a quantity of two calls for two cuts per garment.
Expand **Garment targets by size** to review each size's target, and
**Measurement instructions** for landmarks, procedure and tolerance. The
other sections list stitch settings, seam allowances and placed notions.

Expand **Order quantities** beside the quote buttons to enter garment counts
for the draft's sizes. For example, enter 24 in **S garments** and 36 in
**L garments**, and leave **M garments** blank. In the preview, expand
**Order quantities** to check S, L and the total of 60. The **Piece inventory**
still gives the cut count per garment. The form clears when you open a project.

**Quote pack needs input** lists open fields, such as a missing fabric
assignment or a seam without a stitch type and density. A complete report
shows **Quote ready for review** and remains unapproved. The preview writes
no project files. Opening a different project clears the report.
[Quote declarations and example](command-line.md#preview-the-quote-pack-inventory)

### Save and download a quote pack

Choose **Save quote pack** to check the current draft and save both files
in the open project image. **Download quote JSON** gives the canonical
data. Open **Download printable quote** in a browser to read or print the
HTML. With order quantities entered, both files include the checked counts.
Editing a count clears the current preview and download links. For example,
change 36 to 40 and choose **Save quote pack** again to save a quote for 64
garments. Both downloads remain unapproved. A 3,125 µm measurement tolerance
in the preview appears as 3.125 mm in the printable quote.

Use **Save project image** and download the image to keep the files with
the project, or choose **Save browser copy** when that control is available.
An identical repeat reuses the saved files. A blocked quote or a conflict
at either destination leaves the project unchanged. Opening another
project clears the download links.
[File identities and conflicts](command-line.md#save-a-checked-quote-pack)

## The product browser matrix

These checks use the app at `68d9b8d9` and the edited skirt in headless Chrome
158.0.8127.91 on macOS ARM64. Each drawing check starts at 1120 × 780 and
resizes to 840 × 620. The pixel counts cover the interior of the viewport.

| Check | Observed behavior |
| --- | --- |
| WebGPU | Five pieces at revision `1`, with 13,307 dark pixels at first fit and 8,752 after resize |
| Canvas 2D with GPU acceleration disabled | The same five pieces and revision, with 13,278 dark pixels at first fit and 8,757 after resize |
| Failed opening | A bad folder leaves the skirt drawn. An undrafted project opens with revision `0`, its diagnostic, and a clear canvas |
| Startup module | The release module is 5,288,974 bytes over loopback, uncompressed. It compiles with zero host imports and the picker becomes available |
| Cross-origin isolation | The default server leaves isolation off. A test proxy supplied `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`. Chrome entered cross-origin isolation and produced the same WebGPU pixel counts |
| Cancellation | **Cancel opening** stopped the pending worker and left the already opened skirt available for saving |

Run the checkout launcher and open the saved skirt to check the drawing. For
the delivered module size and isolation headers, use the loopback address that
the launcher prints. For example, with the default port:

```sh
curl -sSI http://127.0.0.1:8766/
curl -sSI http://127.0.0.1:8766/sc_viewer.wasm
```

Other browsers, startup performance targets and supported-device limits remain
part of the supported-platform review. The byte count describes this build.

## The G1 browser run

The G1 run was in **Google Chrome 156.0.8078.80** on **Darwin arm64**, headless, serving from `127.0.0.1` with no special
headers. Reproduce it with:

```text
$ bash docs/tasks/artifacts/browser_run/run_browser_run.sh
load: real Chrome compiled and instantiated the module, with no imports
evaluate: the recipe's values equal the native program's
constraint: the constraint kernel solved in the browser, equal to native
save and reopen: a second browser process reopened the edit from IndexedDB
render: 4585 dark pixels on a real canvas, from the 5 points of the inline SVG
export: the Blob's bytes equal the native program's exported file
control: a fresh profile has nothing to reopen, so IndexedDB carried the project
browser run: 6 steps passed in Google Chrome 156.0.8078.80
```

## Opening a saved project

The G5 WebAssembly entry point loads a saved project image through the
same Rust command bus as the desktop. For example, put the image's UTF-8
bytes in input slot `1` and call `sc_shell_open_project(1120n, 780n)`. An image
maps each relative project path to its hexadecimal bytes. A successful call
returns `0` and makes the viewport state available through the output functions.
The opening state includes the saved revision, inputs, drawing lines and
piece count. Subsequent viewport actions send the drawing state.

| Opening field | Value |
| --- | --- |
| `piece_list` | Draft rows in name order. Each row gives the piece's `name`, `size` and cut `quantity`. |

`sc_shell_save_project()` commits through the same save command and returns the
canonical project image through the output functions. Either call returns a
diagnostic in the output on failure.

Headless Chrome 158.0.8127.91 opened a project saved by the native CLI after a
hip edit. It reported revision `1`, five pieces and 32 drawing lines. It refused
invalid UTF-8 and preserved the open project. An undrafted project opened at
revision `0` with a drawing diagnostic. The browser application calls this entry
point for files chosen through its folder picker.

## What the run does

Two separate Chrome processes share one profile. The first evaluates [the reference skirt's](reference-skirt.md) recipe,
solves one constraint with [the kernel](constraints.md), edits the waist, and saves to IndexedDB. Then that browser
ends, and a second one reopens the project from IndexedDB, draws it and exports a file. Every transcript, the saved project
and the exported bytes must equal what the native `stitchcad` program produces from the same two sessions.

A third browser on a fresh profile must then fail its reopen. Without that failure, the run would not show that
IndexedDB carried the project.

**The drawing is a schematic.** It joins points named by evaluated values with straight lines, because drafting is G2's
job. Export writes SVG, because DXF and PDF are G2's too. The run shows the path from a recipe to a picture and a file
works in a browser, not that the picture is a pattern. Headless Chrome paints offscreen, so a test counted dark pixels
and nobody looked at it.

## The G1 spike matrix

This table describes the recorded Chrome 156 spike. The roadmap check reads
this section and requires a G5 owner for each remaining capability.

| Capability | State | What the run shows, or why not | Owner of what remains |
| --- | --- | --- | --- |
| Chrome 156 on Darwin arm64 | tested | All six steps and the control | G5-SHELLS.11 for the supported list |
| Firefox | not tested | Not run | G5-SHELLS.11 |
| Safari | not tested | Not run | G5-SHELLS.11 |
| Edge | not tested | Not run | G5-SHELLS.11 |
| WebAssembly with no host imports | tested | The module asks its host for nothing | - |
| Startup size | tested | 2,093,428 bytes uncompressed, in a release build. Not optimized for size, and not served compressed | G5-SHELLS.11 |
| Startup time | tested | 5.2 ms to compile and instantiate. One sample on one fast machine | G5-SHELLS.11 |
| COOP/COEP headers | not used | Nothing needs cross-origin isolation, so the run works without these headers. That changes if threads arrive | G5-SHELLS.11 |
| Threads and SharedArrayBuffer | not used | The page is not cross-origin isolated, so `SharedArrayBuffer` is absent. Everything runs on the main thread | G5-SHELLS.11 |
| WebGPU | not used | This Chrome offers it, but the drawing uses a 2D canvas. The baseline is undecided | G5-SHELLS.11 |
| IndexedDB | tested | One image saved in one transaction, 1,864 bytes, and reopened by a second browser process | G5-SHELLS.11 for quota and eviction |
| Canvas 2D | tested | 4,585 dark pixels read back from a real canvas | - |
| Inline SVG | tested | The drawing parsed by the browser and its points read from the DOM | - |
| Export through a Blob | tested | The Blob's bytes equal the native file. The link was built and not clicked, since headless Chrome has no download prompt | G5-SHELLS.11 |
| Cancellation | not implemented | A session runs to its end on the main thread. These take 15.5 ms and 9.6 ms, too short to need it yet | G5-SHELLS.11 |

## Limitations of the G1 browser run

- **Bytes cross one at a time.** That is fine for a small project and slow for a real one. [The runtime profiles chapter](runtime-profiles.md)
  explains why, and a real front end will replace it.
- **The size is unoptimized.** A release build keeps its names and panic messages, and nothing compresses it yet.
- **One tab at a time.** Nothing stops two tabs writing one project, as with two processes on [the native store](project-store.md).
- **A saved image is whole, by IndexedDB's own transaction.** The browser side relies on that rather than the store's
  journal, and the run cannot crash a browser mid-transaction to test it.
- **Eviction is untested.** A browser may clear this storage under pressure, and nothing warns the user yet.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `SharedArrayBuffer` | The browser memory type threads need, which requires cross-origin isolation |
| `127.0.0.1` | This machine's own address, so the page has an ordinary web origin |
