# Native desktop shell

StitchCAD's desktop shell opens a saved project through the same Rust
API as the [command line and MCP server](api-and-mcp.md). The Tauri window
shows the project folder, saved revision and piece count. React supplies the
project controls and wgpu draws the draft.

## Open a saved project

Run the following from the checkout with Rust, Node.js and npm installed.
On macOS, install the Xcode command-line tools as well.

```sh
python3 -I -B scripts/run_desktop.py
```

The first build resolves the locked Cargo and npm packages into local caches.
To build without opening a window, add `--build-only`. Add `--offline` when
the local caches already contain the locked packages. The desktop build and
the CLI have independent dependency declarations. The launcher keeps native
Cargo products under `target/desktop/cargo/` so they can coexist with
workspace CLI and viewer builds. Set `CARGO_TARGET_DIR=target/desktop/cargo`
when running desktop Cargo tests through the
[local producer profile](../build-and-checks.md#local-producer-profile).
WebView data lives under `target/`. Tauri generates its ignored capability schemas under
`apps/desktop/gen/`. On macOS, the WebView uses an ephemeral data store.
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
[Tauri WebView configuration](https://v2.tauri.app/reference/config/#windowconfig)

The desktop CI recipe runs this launcher on `macos-26`, `windows-2025` and
`ubuntu-24.04`, then checks that the resolved build graph excludes Z3.
Windows needs the MSVC tools, WebView2 and Python 3.12 or later. Its build
uses the checkout's scratch directory for `TEMP` and `TMP`, and refuses
directory junctions in the build stores. The Ubuntu runner installs the
WebKitGTK and window-system development packages. A Linux session also needs
a Vulkan driver for drawing. The launcher keeps Mesa caches and XDG data,
cache, configuration and state directories under `target/desktop/runtime/`.
Hosted builds and window-system coverage are tracked separately in G5. The
Windows desktop job enables long paths for Git processes starting with checkout.
This gives Git access to deep source paths without writing runner configuration.
A focused configuration check passed. The hosted checkout and build still need
confirmation under D572.
[Git for Windows long paths](https://gitforwindows.org/git-cannot-create-a-file-or-directory-with-a-long-path.html)
[Windows desktop job at bd2f1569](https://github.com/rdje/stitchcad/actions/runs/47598582151/job/145921310918)
[GitHub runner images](https://github.com/actions/runner-images)
[Mesa cache configuration](https://docs.mesa3d.org/envvars.html#envvar-MESA_SHADER_CACHE_DIR)

The Rust CI job installs Node.js and the Linux development headers before
building the desktop through the same launcher. The build prepares the web
assets and locked Cargo dependencies in the checkout. The roadmap's G5-06
check then tests quote preview and saving offline. Both tests passed on
macOS. Fresh-runner confirmation is tracked under D574.
[Rust job that exposed the cold-cache failure](https://github.com/rdje/stitchcad/actions/runs/47598582226/job/145921310824)

The desktop workspace supplies the small comparison used by `dirs-sys` to
keep the runtime dependency tree within StitchCAD's license policy. The
macOS runtime census checks normal dependencies with procedural macros
excluded. The platform build uses wgpu 30.0.2, whose Naga dependency removed
the CC0 `hexf-parse` crate. Tauri and wgpu stay in the desktop workspace, and
the dependency graphs exclude the Z3 oracle.
[Naga 30.0.2 dependency declaration](https://github.com/gfx-rs/wgpu/blob/v30.0.2/naga/Cargo.toml)

For example, prepare the saved reference skirt in a fresh local directory.

```sh
mkdir -p target/projects/skirt
python3 -I -B scripts/local_environment.py -- \
  cargo run --offline -j 2 -p sc-cli --bin stitchcad -- replay \
  conformance/reference-skirt/session.json target/projects/skirt
```

Enter `target/projects/skirt` in **Project folder**, then choose **Open**.
With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the
project form and summary labels expand. The folder path, saved revision and
piece count still come from the opened project.

The canvas fits the five pieces beneath the controls. Solid dark lines are
cut edges, dashed lines are sew edges, and orange marks are notches. The
WebView's **Pattern lines** legend shows those three swatches below the canvas.
Its **Cut**, **Sew** and **Notch** labels expand in the expanded-text preview
and keep the same swatches and order. Close a details panel to see the legend.
The viewport also draws grain and internal construction lines. Resize the window
to fit the pattern into the new canvas area. The drawing is arranged for
inspection. For a print at actual size, use the [PDF export](pdf-output.md).

Open **Piece list**, **Grading**, **Export draft**, or **Factory Profile**
to give its details more room. The canvas fits the pattern below the
expanded controls. For a three-size order, open **Export draft** to see the
size inputs and quote actions together. Select the same toolbar button again
to close the panel and return that space to the canvas. The focused checks
cover fitting at two macOS display scales and GTK startup on Linux. Live
resize and keyboard checks remain in the native UI verification.

After opening a draft, use **+** and **−** in the top bar to zoom around the
centre of the canvas. Choose **Fit pattern** to bring all pieces back into view.
On macOS, the revised skirt grew around the centre and returned to its original
framing with either **−** after **+**, or **Fit pattern**. The app kept revision
`1` and all five pieces, and both saved test projects matched their original files.

On macOS and Linux, roll the wheel over a seam to zoom around that point. Drag with the
primary mouse button to move the pattern. A drag continues when the pointer
crosses into the toolbar. For example, zoom in on the skirt front's side seam,
drag the piece into view and choose **Fit pattern** to see all five pieces again.
These actions leave the saved revision and project files intact. Windows uses
the toolbar for viewport navigation.

Launch with [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization) to
expand **Fit pattern**, the names of the zoom controls and annotation messages.
For example, **Measure in** expands on the macOS viewport and in the native
Linux GTK panel. Ubuntu 24.04.5 ARM64 displayed the expanded GTK label in an
X11 window. Selecting the skirt front's fold and choosing **cm** showed
**66.0000 cm**. The saved files matched their checksums after the run.

On macOS and Linux, click within 8 screen pixels of a solid cut line to
select its edge. An amber line follows the selected edge as you pan, zoom or
choose **Fit pattern**. The readout at the bottom shows the piece name and the
segment's length. Choose **mm**, **cm** or **in** in **Measure in**. The reference
skirt front's fold reads **660.000 mm**, **66.0000 cm** or **25.98425 in**.
The choice updates the active measurement and follows project opens in the same
window. Open a drafted project to use the chooser. Linux displays all three
unit buttons side by side along the bottom of the viewport.
**Fit pattern** leaves clearance above the readout. Clearing the selection
also clears the readout. Click blank canvas or open a project to clear both.
Both the macOS 27.2.1 window and a Weston 13 Wayland
session on Ubuntu 24.04.5 ARM64 preserved the drafted and undrafted example
projects' saved files during edge selection and navigation.

On macOS and Linux, hold **Shift** and click near a cut corner to snap to its
exact vertex. An amber diamond follows the corner as you pan, zoom or fit the
pattern. Try clicking just inside the lower end of the skirt front's fold edge.
A plain click near a cut line switches back to edge selection. Shift-click
away from a corner to clear the marker. The measurement readout clears when
you snap to a vertex.

macOS and Linux display the saved draft's annotations on the pattern. For example,
the reference skirt shows cut quantity, material and **place on fold at CF**.
Labels follow the pieces when you drag, zoom, fit or resize. Long labels wrap
and may move to stay clear of each other and the measurement panel. A leader
shows the original label position when its box moves away from that point.
When a notice appears, zoom or enlarge the window to make room for more labels.
Opening an undrafted project clears the labels.

On Ubuntu Wayland at 1280 × 800, **Fit pattern** showed all six skirt labels
with room for the GTK measurement panel. The **place on fold at CF** label
followed the skirt front during a drag and wheel zoom. Selecting the fold
still showed its exact length in each of the three units.

Paths are relative to the checkout. The shell checks real directories inside
the repository and on the workspace volume on macOS. Windows project paths
refuse reparse points, including directory junctions. A missing folder or
unreadable project produces a visible error and leaves the previous view
available. A readable project saved before its first draft opens with a
revision and a drawing diagnostic, and clears the previous pattern.

On macOS 27.2.1, the reference skirt displayed all five pieces at revision `0`
before and after choosing **Window → Zoom**. The app refused `../outside`,
opened a saved project with no draft, and then drew the skirt again. The 13
skirt files and three undrafted project files matched independent CLI replays
after the app quit. The visual check ran in a local test bundle containing
the exact executable built by the launcher.

The [development viewer](dev-shell.md) offers interactive viewing and editing.
Both viewers use the [Rust pattern arrangement](viewport.md#arrange-a-draft-for-inspection).
macOS draws through Metal beneath a child Tauri WebView, following the
[measured native topology](canvas-hosting.md). The Windows code uses the same
compositor with Direct3D 12. On Linux, Vulkan renders the pattern image and
GTK paints it below the WebView in the same window. If graphics initialization
fails, the controls can still open the project and show its saved revision
with a drawing diagnostic.
[Tauri child WebView API](https://docs.rs/tauri/latest/x86_64-apple-darwin/tauri/window/struct.Window.html#method.add_child)

In an Ubuntu 24.04.5 ARM64 guest with X11 and Mesa's software Vulkan driver,
the reference skirt opened at revision `0` with five pieces. Resizing the
window from 1080 × 740 to 840 × 620 kept the controls visible and refit the
pattern. The 13 files in the saved project matched their pre-open checksums.
On the same guest, Weston 13.0.0 provided a Wayland session at 1120 × 780.
With only the Wayland display configured for StitchCAD, it opened the same
five pieces at revision `0` and preserved all 13 files.

With Weston using the guest's virtual monitor at 1280 × 800, the wheel kept
the reference skirt's seam under the pointer. The reverse wheel step restored
the original framing, and a drag kept moving the pattern after crossing into
the controls. **Fit pattern** restored all five pieces, and all 13 saved files
matched their original checksums.

The same Ubuntu ARM64 guest ran Xorg (Ubuntu package
`2:21.1.12-1ubuntu1.9`) with Openbox and Mesa software Vulkan. The reference
skirt's selected fold stayed under the pointer during wheel zoom and followed
the pattern during drag. **Fit pattern**, maximize and restore kept all six
labels clear of the measurement panel. The fold read **660.000 mm**,
**66.0000 cm** and **25.98425 in**. Opening the undrafted project cleared the
canvas and measurement. All 19 saved fixture files matched their original
checksums. An automated Shift-click kept the edge highlight in this QEMU
fixture. Physical modifier delivery remains part of native input testing.

The desktop and project-store tests passed `cargo check` for
`x86_64-pc-windows-msvc` using Rust 1.100.1 and LLVM 18 on Ubuntu ARM64.
The hosted build and the Windows window need separate G5 checks, along with
hardware rendering measurements, interactive drafting and installation.

## Inspect the draft pieces

Open the reference skirt and choose **Piece list** in the top bar. The panel
shows the saved draft's name, size and cut quantity for each piece in name
order. Its caption gives the active project and revision. Edit the source
draft and reopen it to update these read-only values. Scroll inside the panel
to see more rows. Choose **Piece list** again to restore the project summary.

Choose a name to highlight that piece's full cut outline. For example,
`waistband_interfacing` appears at size M with a cut quantity of one. Press
**Enter** or **Space** with its button focused to select it from the keyboard.
Zoom and **Fit pattern** keep the highlight on the piece. Where the canvas
supports pointer picking, an edge or vertex pick marks its row and a click
in open space clears the selection. Opening a different drawing also clears
it. The list shows the same draft as the canvas and leaves the saved project
intact. The [browser piece list](browser-capabilities.md#inspect-the-draft-pieces)
uses the same ordering.

If the desktop opens the project and its drawing is unavailable, choose
**Piece list** to see **Authored draft pieces** in saved order. For example,
the reference skirt's left back row names the right back as its mirror
source and shows a cut quantity of one. Use the caption to check the
project and revision. When the saved structural model validates, each
row also shows its named cut copies. The row selection for highlighting
an outline is available when the drawing is ready.
[Saved draft inspection](api-and-mcp.md#inspect-a-saved-draft)

After selecting a piece, scroll below the rows to **Draft label text**. For
`skirt_front`, the draft shows **shell** and a separate **place on fold at CF**
line. This text comes from the same draft as the canvas annotations. The six
authored lines in the reference skirt preview also appear in its default A0
PDF. [Printed labels](pdf-output.md#what-is-on-the-paper)

**Cut instructions** uses the checked cut plan for the selected piece. A
panel can show **Face up** on its named fabric fold, and a paired piece can
show its hand and companion. The label fabric and colorway also come from
those declarations. An undeclared piece stays open. If a named fold is
missing, the canvas stays available and the panel shows its diagnostic.

**Named cut copies** appears in the selected piece's cut instructions
when the published model has copies for that piece. For example, a
two-copy panel can show **first cloth · Authored** and **second cloth ·
Reflected** in their saved order. The list comes from the same
revision as the piece.

**Material assignment** shows the checked material name, exact revision and
source. For example, the panel for **Main cloth** shows revision **7** and
its source identifier. A facing with an open assignment can show **choose
facing cloth**. If the piece has no assignment, the panel says so. [Material declarations](command-line.md#previewing-the-release-manifest)

**Assembly layer** below the rows shows the selected piece's ordering index.
A panel and its mirrored facing can both show −2, with a lining at an
explicit 0. **Unspecified** means the piece has no declared or inherited
layer. [Drafting a garment](command-line.md#drafting-a-garment)

With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the
desktop piece list expands its headings and checked cut instructions. The
part names, material revisions and drafted label lines stay readable as
saved, including **place on fold at CF** on the reference skirt.

The macOS 27.2.1 window showed all five revision `1` rows through the
scrollable panel and kept **Fit pattern** available. A refused path retained
the list, and opening an undrafted project cleared it. All seven saved
fixture files matched their original checksums after the app closed.

The focused renderer test verified the highlight for each segment of a closed
outline. Live selection checks are tracked in G5.

## Inspect the grading size set

Open the reference skirt and choose **Grading** in the top bar. The panel
shows base size **M** and the saved order **XS, S, M, L, XL** alongside the
project and its revision. An invalid override shows its reason while the
sample drawing stays available. A draft without a declared set shows that
the sizes are open. Choose **Piece list** to return to the piece details.
[Grading size sets](grading.md#a-size-set)

With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the
desktop grading control names and export save notices expand. For example,
**Save graded export** uses the expanded interface text and reports the saved
file names under the selected mode.

## Regenerate sizes from the recipe

With the reference skirt open, choose **Grading** and then **Regenerate
from recipe**. The report lists XS through XL and names the saved revision.
Expand a size to see its canonical digest and the findings for each seam.
Regeneration evaluates the project in the open drawing, keeps the sample
visible and writes no project files. A failed size shows its reason. A new
project clears the report, and a refused open retains it.
[Recipe regeneration](grading.md#regenerating)

## Grade with rules and compare the paths

In **Grading**, select **Grade with rules**. The rule report uses the same
open project and sample as recipe regeneration. For the reference skirt,
it compares 275 quantities and shows 16 findings beyond tolerance. Expand
the findings to inspect the size, difference, tolerance class and owner.
Each size gives its digest, seam findings and any fixed-contour conflicts.
**Regenerate from recipe** switches back to the recipe report.
[Comparing the two paths](grading.md#comparing-the-two-paths)

## Check the smallest and largest sizes

Choose **Check extreme sizes** in **Grading**. The report names StitchCAD as
the reader of its own generated rule data. Expand XS or XL in the reference
skirt report to see the individual verdicts and the seam-ease failure at
each end. An undeclared bound appears as **No limit declared**. The check
uses the open drawing's session and writes no project files.
[Extreme-size checks](grading.md#the-two-ends-of-the-set)

With [`--pseudo-preview`](i18n-architecture.md#7-pseudolocalization), the
desktop result headings and verdicts expand. For example, the XS waist
comparison shows **-779 µm**, and **No limit declared** expands for a
check without a bound.

## Save a graded set

Open the reference skirt and choose **Grading**. Select a **Graded DXF
mode** and choose **Save graded export**. StitchCAD lists the files
it saved under `exports/` in that project folder. The sample drawing
stays visible.

| Choice | Files |
| --- | --- |
| **Named layers + rule file (R12)** | `graded-base_plus_rules.dxf`, `graded-base_plus_rules.rul` and both records |
| **Numbered layers + rule file (R13)** | `graded-embedded_rules.dxf`, `graded-embedded_rules.rul` and both records |
| **All size contours (R13)** | `graded-all_contours.dxf` and its record |

For example, the last choice saves `target/projects/skirt/exports/graded-all_contours.dxf`
and `graded-all_contours.dxf.record.json` in the same folder. Keep the records
and any rule file beside the DXF. All modes use the sew line for grading
and leave allowance generation to the receiver.

If the project changed on disk after opening, the save refuses. Open the
project again to export from the new drawing. A refusal leaves earlier
exports in place and the panel shows its reason.
[Grading modes and losses](grading.md#the-three-modes)

## Save a Factory Profile DXF draft

Open a drafted project and choose **Export draft**. Choose **Named-layer
DXF** under **Draft format** and select a saved edition that accepts it.
For example, choose `cutting-room · 1.0.0` and select **Save draft**. StitchCAD saves
`exports/factory/cutting-room/1.0.0.dxf` and its companion record and
shows both paths. Keep the files together to retain the selected edition,
export settings and profile qualifications.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
the form expands its labels and save messages while preserving the edition
identifier, version and paths. An invalid HPGL width returns focus to
**Usable roll width (mm)** and shows the supported precision.

For a cut contour with bound notches, choose **Sample** or **Production**
under **Notch dimensions**. The resulting file name includes the choice.
The draft is unapproved in either case. If the DXF or companion already
exists, select **Replace the existing draft** before saving that pair.
An invalid profile, refused contour check or newer disk drawing leaves
the previous files in place. Reopen a changed project before saving again.
[Factory Profile DXF rules](dxf-output.md)

## Save a Factory Profile HPGL draft

In **Export draft**, choose **HPGL** and a saved edition that accepts
it. Enter the plotter’s **Usable roll width (mm)** with up to three
decimal places. For example, `2000.125` supplies 2,000,125 micrometres
to the writer. Choose notch dimensions when the cut contour has bound
notches, then select **Save draft**.

With `plotter · 1.0.0`, that width saves
`exports/factory/plotter/1.0.0-2000125um.plt` and its companion record.
The saved pen assignment and the usable width govern the plot. A pen
map with only an offered default blocks the draft. Changing the width
clears the previous result and the replacement choice.
[Factory Profile HPGL rules](command-line.md#exporting-a-factory-profile-hpgl-draft)

## Save a Factory Profile PDF preview

In **Export draft**, choose **PDF preview** and a saved edition that
accepts PDF. Choose **A0**, **A0 tiled**, **A3 tiled** or **A4 tiled**
under **Paper layout**. For example, choose `paper-review · 1.1.0`,
select **A4 tiled** and choose **Save draft**. The project saves
`exports/factory/paper-review/1.1.0-a4-tiled.pdf` and its record together.

The saved units determine whether the scale square reads 100 mm or
10 cm. Print at actual size and measure the square before using the
pattern. If the units field is open, a default in the saved edition
still leaves both outputs blocked. The preview remains unapproved.
[True-scale printing and Factory Profile previews](pdf-output.md#factory-profile-previews)

## Check a draft’s production inputs

In **Export draft**, choose a format and a saved edition. Enter the
usable roll width for **HPGL** or choose the paper layout for **PDF
preview**. Select **Check production inputs** to check the selected
writer’s inputs against the open drawing. The check uses production
notch dimensions, including when a draft uses **Sample**.
The desktop runs the check in a separate process using a copy of the
current project, including its open drawing and saved profile editions.
Choose **Cancel production check** during the check to stop the worker.
The open drawing, selected edition and writer settings stay available.
For example, cancel an HPGL check, change the usable roll width and
select **Check production inputs** again.

A blocked result shows the reason and the field when the writer can
identify one. For example, a named DXF check can refuse an open units
field that offers millimetres. If the check passes, open **Artifact
digests** to see the profile digest and each checked file’s digest and
size. The check leaves the result unapproved and writes no export files.
Changing a setting clears the displayed result.
[Production policy and approval](release-contract.md)

## Preview a production manifest

Select **Preview production manifest** with the same format, saved edition
and writer settings. The desktop checks the copied drawing in its worker
and shows the design revision, the proposed file digests and the open
production dependencies. For example, an assumed shrinkage pair identifies
the edition responsible for the value.

Open **All manifest fields** to review the nine fields, including materials,
sizes and the approval binding. Package completeness stays pending. The
preview writes no files. **Cancel manifest preview** stops the worker and
returns focus to the preview button with the same settings selected.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
check and manifest messages expand alongside their evidence labels. For
example, a pending release dependency keeps its field path and the
responsible profile edition visible. **All manifest fields** keeps the
exact report available for review.
[Manifest fields and release scope](release-contract.md#2-the-manifest-field-by-field)

## Prepare a release candidate

Select **Prepare release candidate** with a complete draft, a saved
edition and the writer settings. For example, choose **PDF preview**
with **A4 tiled** after reviewing the production manifest. Preparation
checks the package scope and verifies two renders against each other.
An unresolved production dependency blocks the entire save.

The desktop saves the unapproved manifest, artifact and companion
together under `release-candidates/<sha256>/` in the open project
folder. The result shows the identity and manifest path. Repeating the
same request verifies and reuses the saved candidate. A changed project
or conflicting candidate bytes blocks the save.
[Candidate identity and approval](release-contract.md#3-identity-approval-and-stale-ification)

### Combine release targets

Choose a format, saved edition and writer settings, then select **Add to
release candidate**. For example, add **HPGL** at 320 mm usable width,
then **PDF preview** with **A4 tiled**. The list preserves each target's
settings and order. **Update candidate target** replaces a target's
settings in place. Remove a target and add it again to move it to the end.
In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
the target actions and preparation messages expand. For example, an HPGL
target entered at 320.125 mm retains all three decimal places in the list.

Select **Prepare selected targets** to save one unapproved candidate
with one manifest and an artifact and companion for each target. If any
target is blocked, the entire save is refused. The candidate uses the
open drawing and production policy, including production notch dimensions
where bound by the profile.
[Combined candidate requirements](release-contract.md#3-identity-approval-and-stale-ification)

## Preview a quote pack

Open a drafted project, choose **Export draft**, then choose **Preview quote
pack**. The report uses the open design revision. For example, expand
**Garment targets by size** to review the waist target in S, M and L, and
**Measurement instructions** to see where to measure and the allowed
tolerance. The other sections show cut quantities and fabrics, stitch
settings, per-edge allowances and placed notions.
Scroll inside **Export draft** to see lower controls and review sections.

**Quote pack needs input** names each draft field that still needs attention.
For example, a missing stitch declaration names its seam. A complete quote
shows **Quote ready for review** and remains unapproved. The preview writes
no project files. It is available before a Factory Profile edition is selected.
[Quote declarations and example](command-line.md#preview-the-quote-pack-inventory)

Expand **Order quantities** in **Export draft** to give garment counts by
size. For example, enter 24 in **S garments** and 36 in **L garments**.
Leave **M garments** blank to omit that size. Choose **Preview quote pack**
and expand **Order quantities** in the review to confirm the total of 60.
The piece inventory still shows cut quantities per garment.

### Save a checked quote pack

Choose **Save quote pack** in **Export draft**. The app checks the active
drawing and saves the canonical JSON and printable HTML together under
`exports/` in the open project folder. The report shows both file paths.
Open the HTML file in a browser to read or print it. For example, the
garment targets chart shows the measurement for each declared size in
millimetres. The per-garment specification and any order counts remain
unapproved. Editing a count clears the current review and save receipt.

An identical repeat reuses the saved files. A blocked quote or different
bytes at either destination refuse the save and leave the project intact.
[File identities and conflicts](command-line.md#save-a-checked-quote-pack)

## Preview a Factory Profile

Open a saved project folder and choose **Factory Profile**. Enter the
profile name, edition and receiving software. Choose the factory's answers
for drawing units, DXF version, the line on the cut layer and who adds the
seam allowance. The panel is available with a saved project before it has
a drawing.

For example, enter `cutting-room`, edition `1.0.0`, maker **Example**,
software **CAD** and version `13.x`. Choose **Millimetres**, **Release 12**,
**The cut boundary** and **I don’t know yet** for allowance. **Preview
profile** lists the three requirements and shows the open allowance as
**Blocks release**. The project keeps its original files.

If a value is refused, correct the highlighted field and preview again.
A successful open clears the form, including when you reopen the same
folder. A refused open keeps its current answers.
[How the guided preview is built](factory-profiles.md#preview-guided-answers)

### Save the reviewed edition

Choose **Save reviewed edition** to add it to the open project folder.
In the example above, the panel confirms
`profiles/cutting-room/1.0.0.json` inside that folder. You can save the
private edition with an open answer. Its **Blocks release** effect
still applies when you prepare the named DXF.

If the factory changes its drawing units to centimetres, use a higher
edition such as `1.1.0`, preview the updated answers and save. Both
editions stay available after reopening the project. Changing an
answer clears the previous preview. If another session saves the
project first, reopen the folder and review your answers again.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
the setup actions and save messages expand. The engine supplies the
questions, answer labels and field diagnostics. For example, the save
confirmation keeps the exact cutting-room edition path visible.

### View a saved edition

Choose **Saved editions** in the **Factory Profile** panel, select
`cutting-room · 1.0.0` and choose **View edition**. StitchCAD displays the
receiver, values and open answers from that edition. Numbers keep their
exact stored digits, and the setup form keeps your current answers.

The list refreshes when you open it or save another edition while it is
expanded. A successful project open clears the previous selection. If
one file is unreadable, its path and reason appear beside the checked
editions. The [expanded-text preview](i18n-architecture.md#7-pseudolocalization)
expands the inventory and reading messages. For example, you can still
select the pinned cutting-room edition and read its values at full precision.
The review also expands **Allowed values**, provenance, evidence and rule
headings while keeping their stored values and order visible.
[How editions are checked](factory-profiles.md#find-a-private-edition)

Choose **Uncertainty and evidence** to see how each saved answer is
classified and which exact observations support it. Open a claim to
compare its receiver, import settings and artifact digests.
[Desktop example](factory-profiles.md#view-uncertainty-and-evidence-on-desktop)

Open **Format inputs** within that panel to check an accepted writer’s
required settings before producing an export.
[Format check example](factory-profiles.md#check-format-inputs-on-desktop)

### Preview a change to a saved parameter

After **View edition**, choose **Edit parameters**. Choose an enum,
Boolean or numeric field under **Saved fields** and enter the next edition
number. For example, view `cutting-room · 1.0.0`, select **Drawing units**, enter
`1.1.0`, then choose **Known** and **Centimetres**. **Preview change**
shows the proposed edition and each target’s discrete constraint result.
An authored rule that still requires millimetres appears as a conflict.

In the [expanded-text preview](i18n-architecture.md#7-pseudolocalization),
the editor expands **Saved fields**, **Answer state** and the review
actions. The centimetre value and the edition numbers stay exact. A
refused save displays the failure beside the reviewed proposal.

When a changed value no longer matches an observation, review the
evidence reference in the saved edition. You can clear the reference
for the proposed field while retaining the original observation.
Previewing works with an open saved project, including one without a
drawing. It leaves the saved editions intact.
[Typed preview contract](factory-profiles.md#preview-a-parameter-change)

The expanded-text preview also expands **Offered default**, **Artifact
effect**, **Source of preference** and the evidence checkbox. For
example, choose **Preference** and **Centimetres**, then enter the
source. The preview keeps the selected units and the source text.

### Add a parameter

In **Edit parameters**, choose a field under **Add a field**. It starts
as **Unknown**. For example, choose **Maximum cutting width**, enter
the next edition number, and choose **Known** with `1500.25` for a width
of 1500.25 mm. **Preview change** includes the new field. If the answer
is still open, leave it **Unknown** and set an artifact effect if needed.
New enumerations use the registered choices for their field.

### Edit allowed values

For **DXF version** and other enumerations, **Allowed values** shows
the choices in solver order. Use **Earlier** or **Later** to reorder
them, or **Remove** to exclude one. Keep at least one choice. To
restore one you removed, select it beneath the list and choose **Add**.

For example, move **Release 2000** before **Release 13**. Choose
**Preview change** to review the order. The current answer is
preserved while it is still allowed. If you remove a **Known**
answer, choose another allowed value before previewing.

The expanded-text preview expands the ordered list controls and their
accessible names, for example **Move Release 2000 earlier**. The
reviewed edition carries the registered value and edited solver order.

For a Boolean, select **Restrict allowed values** to narrow or order
the choices. For **Line on the cut layer**, you can allow **The cut
boundary** while the answer remains **Unknown**. Clear the checkbox
to allow either value. [Profile parameters and solver order](factory-profiles.md#a-parameter)

### List allowed numbers

For **Maximum cutting width** or **Minimum knife radius**, select
**Restrict allowed values** to enter a list of exact positive numbers.
An answer or offered default already in the field starts the list.
Enter another number under **Allowed values** and choose **Add**.
For example, list the widths `1500.25` and `1650.125` mm and use
**Earlier** or **Later** to arrange them in solver order.

Choose **Solver choice** to let StitchCAD search the list, or select
the number observed for a **Known** answer. An **Unknown** answer can
offer a listed default while it remains open. **Preview change** checks
that the list is nonempty and the numbers are distinct. Clear
**Restrict allowed values** to return to a single number.
[Exact profile values](factory-profiles.md#a-parameter)

### Edit notch geometry

In **Edit parameters**, choose **Production notch** or **Sample notch**.
For example, set **Production notch** to **Known** and choose a
**V-shaped notch**. Enter `3.125` for **Depth (mm)**, `1.25` for
**Width (mm)** and `2.125` for **Sample value (mm)**. Sample-room
exports use the depth in **Sample notch** when it supplies the geometry.

Width is optional in the profile. A drawn V requires width when
preparing a named DXF draft. For an **Unknown** notch, leave the
geometry blank or enter a complete offered default and choose the
artifact effect. [Notch fields and writer behavior](factory-profiles.md#a-parameter)

The expanded-text preview expands the shape prompt, dimensions and
sample-value hint. The millimetre symbol stays readable. Production
and sample notches retain their own saved dimensions.

### Edit material shrinkage

In **Edit parameters**, choose **Material shrinkage**. For example,
choose **Known**, use `2.125` for **X shrinkage (%)** and `-1.375` for
**Y shrinkage (%)**, then choose **Preview change**. The resulting
edition keeps the exact X and Y percentages and their stage after
grading and before export.
Expanded text keeps the X and Y axis labels and percent symbol readable.

For **Unknown**, leave both default inputs empty or supply both X and Y.
Choose an artifact effect if needed while the measurement is open.
[Material compensation in a Factory Profile](factory-profiles.md#a-parameter)

### Assign plotter pens

In **Edit parameters**, choose **Plotter pens** and **Known**. For
example, use pen `3` for **Cut** and pen `6` for **Draw**. Enter
at least one positive whole number. Leave unused functions blank.

For **Unknown**, leave every function blank or enter the assignments
you want to offer as a default. The answer stays open with the artifact
effect you select. Choose **Preview change** to check the proposed
edition before saving. [Plotter pen maps and HPGL output](factory-profiles.md#a-parameter)

### Save the reviewed change

After reviewing the proposed values and constraint results, choose
**Save reviewed change**. StitchCAD saves the exact edition in the open
project folder and refreshes **Saved editions**. For the drawing-units
example, both `cutting-room · 1.0.0` and `cutting-room · 1.1.0` remain
available after reopening. If you change an input, preview it again
before saving. If another session changes the project first, reopen it
before reviewing and saving a new change.

### Edit accepted targets

In **Saved editions**, view a profile and choose **Edit accepted targets**.
Enter the next edition number and select the targets the receiver accepts.
For example, keep **Named-layer DXF**, add **HPGL plotter draft**, and
choose **Preview change**. The review shows the proposed target list and
the constraint checks for those targets.

The expanded-text preview expands the editor labels and review actions.
The target choices retain their registered names and IDs, and a saved
edition reopens with the same choices checked.

If a rule names a target you remove, the preview identifies its scope.
Retain the target or revise the rule before removing it. **Save reviewed
change** writes the exact proposed edition to the open project folder.
Earlier editions stay available in **Saved editions** after reopening.
[Accepted-target preview contract](factory-profiles.md#preview-accepted-artifact-targets)

### Reorder or remove saved rules

In **Saved editions**, view an edition with rules and choose **Edit saved
rules**. Enter the next edition number. Read the explanations beside the
rule names. Use **Move earlier** and **Move later** to change their order,
or uncheck rules you want to omit. Uncheck every rule for an empty list.

In expanded text, the move controls expand and their accessible names
include the rule ID. The editor keeps the listed rule names and
explanations alongside the controls.

Choose **Preview change** to see the new order and its constraint checks.
For example, move the DXF version rule before the drawing units rule, then
choose **Save reviewed change**. The project saves the exact retained
conditions and sources in the new edition. Reopen the project to see both
editions. [Saved rule preview contract](factory-profiles.md#reorder-saved-rules-by-id)

### Add a choice rule

View a saved edition and choose **Add a rule**. Enter the next edition,
give the rule a short name and record its source. For example, choose
**Line on the cut layer** and **The cut boundary**, then select
**Named-layer DXF** to scope the rule to that target. **Whole profile**
applies the requirement to every accepted target.

Choose **Preview change** to see the requirement and its constraint
checks beside the earlier rules. **Save reviewed change** writes the
exact proposed edition to the open folder. Both editions are available
when you reopen the project.
[Guided rule preview contract](factory-profiles.md#preview-a-guided-choice-requirement)

In expanded text, the **Required value**, **Applies to** and **Source**
labels expand. The registered value and target, and the source you enter,
carry into the new rule.

### Add a length rule

In **Add a rule**, choose a declared **Maximum cutting width** or
**Minimum knife radius**. Set **Comparison** to **At most** or
**At least**, then enter the limit in millimetres. For example, give
the receiver's minimum knife radius as **At least** `1.25` mm.

The expanded-text preview also expands the comparison labels, and the
millimetre symbol and entered limit stay exact.

Enter the next edition number, rule name and source. **Preview change**
shows the exact limit and the constraint checks. **Save reviewed change**
writes the new edition to the open folder and keeps the earlier editions.
[Length limit contract](factory-profiles.md#preview-a-guided-length-limit)

The expanded-text preview also expands constraint verdicts. A conflict
still identifies the checked target or profile and keeps the engine’s
explanation, including exact numbers.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `scripts/run_desktop.py` | Builds the local chrome and starts the desktop window |
| `--build-only` | Builds the native executable without opening a window |
| `--offline` | Uses the checkout's existing dependency caches |
| `TEMP`, `TMP` | Windows temporary directory settings pointed at the checkout scratch directory |
| `apps/desktop/gen/` | Ignored directory where Tauri generates capability schemas |
| `target/projects/skirt` | Example local directory holding the saved reference skirt |
| `inspect_project` | Desktop command that opens the saved project through `sc-api` and prepares its view |
| `navigate_viewport` | Desktop command for centred zoom and fit |
| `set_panel_open` | Adapts the native controls and viewport when details open or close |
| `preview_quote_pack` | Desktop command that checks the current session and drawing before previewing a quote |
| `save_quote_pack` | Desktop command that checks the current session and drawing before saving the quote files |
| `dirs-sys` | Transitive native library that resolves OS user directories |
| `hexf-parse` | Hexadecimal number parser removed from the native shader dependency graph |

Desktop command integrations can pass the [quote request settings](command-line.md#include-order-quantities)
as JSON text. For example, `{"order_quantities":{"M":24}}` requests 24 size M
garments. Both commands parse the count as a whole number after confirming the
open project and drawing revision. The save returns the paths and digests for
the checked JSON and printable HTML. Omitting the request gives the usual
per-garment quote.
