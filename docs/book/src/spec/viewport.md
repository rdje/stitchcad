# Viewport

The `sc-viewport` crate maps between a pattern's coordinates and the screen,
answers what is under the pointer, and arranges a draft for inspection. The
[development viewer](dev-shell.md) consumes that arrangement. The
[canvas-hosting spike](canvas-hosting.md) measured the shared coordinate math,
picking and snapping. The [desktop app](native-desktop.md) fits this same
drawing in a native wgpu surface.

## Navigate a pattern

Open a drafted project in the [browser app](browser-capabilities.md). Drag the
canvas to move the pattern. Roll the wheel over a seam to zoom around that point.
The **+** and **−** controls zoom around the centre of the viewport. Choose
**Fit pattern** to bring all the pieces back into view.
[Native desktop navigation](native-desktop.md#open-a-saved-project) includes
wheel zoom and pointer drag on macOS and Linux.

With the viewport focused, the arrow keys pan in 32-pixel steps, **+** and **−**
zoom, and **Home** or **0** fits the pattern. For example, focus the skirt's
viewport, press the right arrow to look farther right, and press **Home** to
return to the whole skirt. An undrafted project displays its drawing diagnostic
and disables the viewport controls.

In Chrome 158.0.8127.91, the wheel kept a cut vertex under the pointer and the
reverse wheel movement restored the same drawing. A drag continued outside the
viewport and **Fit pattern** restored the original framing. The saved project
images before and after navigation matched byte for byte with both renderers.

Launch the browser with [expanded text](i18n-architecture.md#7-pseudolocalization)
to preview the viewport copy. For example, **Fit pattern**, the names of the
zoom controls, and the cut-edge readout expand. The readout retains the draft's
piece name and its formatted measurement, such as **660.000 mm**.

## Select a cut edge

In the browser app, click within 8 screen pixels of a solid cut line. StitchCAD
highlights the edge and shows its piece name and measured length at the bottom
of the viewport. For example, the long straight fold edge on the reference
skirt front reads **660.000 mm**. The highlight follows that edge when you zoom,
drag or choose **Fit pattern**, and the measurement stays the same.

The readout measures the selected segment of the cut outline. On a curve, click
one of the segments that draws the curve to read that segment's length. The
geometry kernel rounds the draft-space distance to the nearest micrometre
before the browser converts it to the unit chosen in **Measure in**. The
skirt fold reads **660.000 mm**, **66.0000 cm** or **25.98425 in**. The choice
stays in effect while you open projects in the same tab. It leaves the draft,
saved revision and project files intact.

With the viewport focused, pan the desired cut line to the centre marker and
press **Enter**. Click open space to clear the selection. Opening a different
project also clears it. Chrome 158.0.8127.91 showed the same highlight and
keyboard result with WebGPU and Canvas 2D. The saved project image matched
byte for byte before and after the selection.

In the browser's [Piece list](browser-capabilities.md#inspect-the-draft-pieces),
choose `skirt_front` to highlight its full cut outline. The camera stays in its
current position. Choose a cut edge to measure it or click open space to clear
the outline. The [native list](native-desktop.md#inspect-the-draft-pieces) also
highlights a full cut outline.

The [native viewport on macOS and Linux](native-desktop.md#open-a-saved-project)
uses the same cut-edge search and marks the selected edge in amber through pan,
zoom and fit. Select the skirt front's fold edge to see its piece name and
**660.000 mm**. Choose **cm** in **Measure in** to read **66.0000 cm**.
Project opens retain the unit in the same window. A click in open space, a snap
to a corner or a project open clears the readout.

## Snap to a cut vertex

Hold **Shift** and click within 8 screen pixels of a corner on the cut outline.
For example, Shift-click near the bottom of the skirt front's fold edge. A
diamond marks the exact cut vertex and the viewport shows its piece name. With
the viewport focused, pan the corner to the centre marker and press
**Shift+Enter** for the same result.

A plain click selects an edge. Shift-click in open space clears the selection.
The marker follows its vertex as you pan, zoom or fit the pattern. Chrome
158.0.8127.91 snapped to the same skirt corner with WebGPU and Canvas 2D and
preserved all saved project image bytes.

On macOS and Linux, hold **Shift** and click near a corner on the native canvas.
The amber diamond marks the exact cut vertex. Shift-click just inside the skirt
front's lower fold corner, then drag or use **Fit pattern** to see it follow
the corner. On Ubuntu Wayland, a click with the Shift modifier active marked
the same corner through pan, zoom and fit. The saved files were identical.

## Read draft annotations

The browser, macOS app and Linux app display the draft's labels on the pattern.
The reference skirt shows piece names, size, cut quantity, material and the **place on fold at CF**
instruction. Long labels wrap. When labels need to shift to make room, a line
connects the box to its authored location. Zoom or enlarge the viewport when
the app reports that some labels need more room. Choose a piece in the
[browser list](browser-capabilities.md#inspect-the-draft-pieces) to read its
draft label text at any zoom.

Chrome 158.0.8127.91 displayed all six skirt labels at 1120 × 780 and
840 × 620 with both renderers, and macOS 27.2.1 displayed the same six at
1080 × 740 and 960 × 680. Ubuntu 24.04.5 ARM64 displayed all six with Weston
13 at 1280 × 800 and in both the normal and maximized Xorg window. The
labels stayed clear of the measurement readout when an edge was selected.
Preview placement leaves the draft labels and exported anchors intact.

## Arrange a draft for inspection

`PatternScene::from_pattern` places pieces in name order, with a 20 mm gap.
It starts another row when the next piece would cross the 1,200 mm row width.
The view's y axis points down. Cut and sew boundaries, grain, internal lines,
notches and label positions keep their relative coordinates in whole micrometres.
The renderer chooses how to draw each layer. The layout is a view of one draft
and leaves its design coordinates and saved files intact. If the combined
layout exceeds the coordinate range, the viewport returns an error.

## The mapping cannot drift

A view holds its position and zoom as exact fractions, so zooming out again returns to exactly the same view, however
many times. A renderer that accumulates floating-point moves loses a little on every step, and nobody sees it until a
pick lands on the wrong edge.

```rust
use sc_viewport::{Point, View, ZOOMS};

let start = View::new((1, 1)).expect("a zoom").pan(123, 456).expect("a pan");
let mut view = start;
for _ in 0..1000 {
    for zoom in ZOOMS {
        view = view.zoom_about(zoom, 400, 300).expect("in range");
    }
    view = view.zoom_about((1, 1), 400, 300).expect("in range");
}
assert_eq!(view, start);

// At 1:1, 4 pixels are 1 millimetre, which is 1000 micrometres.
let plain = View::new((1, 1)).expect("a zoom");
assert_eq!(plain.pixel_of(Point { x: 1000, y: 2000 }).expect("in range"), (4.0, 8.0));
assert_eq!(plain.point_of_pixel(4, 8).expect("in range"), Point { x: 1000, y: 2000 });
```

## Picking and snapping

Both compare distances as exact integers, so a near tie cannot go the wrong way, and a real tie goes to the earlier
piece and edge. `pick` answers which edge lies within reach of a point. `snap` finds the nearest vertex,
and `snap_within` applies a micrometre reach to that search.
Edge distance comparisons keep exact fractions even when squaring a cross product exceeds 128 bits.
The reach is inclusive. For example, a point 5 µm from an edge is selectable with a 5 µm reach.
Vertex comparisons keep the carry when the two squared differences exceed 128 bits, so
the nearest vertex stays correct even for points at opposite ends of the coordinate range.

```rust
use sc_viewport::{pick, snap, Piece, Point};

let square = Piece {
    outline: vec![
        Point { x: 0, y: 0 }, Point { x: 1000, y: 0 }, Point { x: 1000, y: 1000 }, Point { x: 0, y: 1000 },
    ],
    annotations: vec![],
};
let pieces = [square];
let edge = pick(&pieces, Point { x: 500, y: 3 }, 10).expect("on the top edge");
assert_eq!((edge.piece, edge.edge), (0, 0));
assert_eq!(pick(&pieces, Point { x: 500, y: 500 }, 10), None);
let vertex = snap(&pieces, Point { x: 990, y: 980 }).expect("there are vertices");
assert_eq!((vertex.piece, vertex.edge), (0, 2));
```

## How it is checked

Run `cargo test -p sc-viewport`. Every pick and snap probe in the corpus must name its declared entity, and each snap is
checked again by brute force written apart from the function. Screen and world agree within half a pixel across the whole
zoom ladder, and 1,000 round trips return to exactly the same view.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `sc-viewport` | The crate |
| `PatternScene::from_pattern` | Arranges a draft to draw and inspect in a viewport |
| `View::zoom_by` | Applies a relative zoom around a fixed screen point |
| `pick` | The edge within reach of a point |
| `snap` | The vertex nearest a point |
| `snap_within` | The nearest vertex within reach of a point |
