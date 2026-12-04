### Quote pack controls and status in the application shells.

quote-preview = Preview quote pack
quote-checking = Checking quote pack…
quote-preview-error = The quote pack could not be previewed.
quote-save = Save quote pack
quote-saving = Saving quote pack…
quote-saved-project = Unapproved quote pack saved in the project folder.
quote-save-blocked = Preview the quote pack to see which draft fields need input.
quote-save-error = The quote pack could not be saved.
quote-saved-image = Unapproved quote pack saved in the project image.
quote-preview-region = Quote pack preview
quote-download-region = Quote pack downloads
quote-download-json = Download quote JSON
quote-download-html = Download printable quote

### Quote review. INTEGER formats exact whole-number strings from the engine.

quote-ready = Quote ready for review
quote-needs-input = Quote pack needs input
quote-context = Design revision { $revision } · Per garment · Unapproved
quote-context-issued = { $style } · { $version } · { $date } · { quote-context }
quote-pieces = Piece inventory
quote-piece = { $name } · { $size } · Cut { INTEGER($quantity) } · { $material }
quote-size-open = Size open
quote-fabric = { $name } · Revision { $revision }
quote-fabric-open = Fabric open
quote-targets = Garment targets by size
quote-target = { $size } · { $name } · { INTEGER($targetUm) } µm
quote-instructions = Measurement instructions
quote-instruction = { $name } · { $firstLandmark } → { $secondLandmark } · { $procedure } · ±{ INTEGER($toleranceUm) } µm
quote-sewing = Sewing
quote-seam = { $name } · { $sideA } to { $sideB } · { $stitch }
quote-seam-open = { $name } · Seam references open
quote-stitch = { $type } · { $spi } stitches per inch
quote-stitch-open = Stitch settings open
quote-allowances = Seam allowances
quote-allowance = { $piece } · { $edge } · { INTEGER($widthUm) } µm · { $corner }
quote-segment = Segment { INTEGER($segment) }
quote-corner =
    { $corner ->
        [miter] miter
        [slant] slant
        [trim] trim
        [step] step
        [envelope] envelope
       *[other] Corner open
    }
quote-notions = Notions
quote-notion = { $name } · { $kind } · { $count }
quote-notion-kind =
    { $kind ->
        [button] button
        [centred_zipper] centred zipper
        [hook_and_bar] hook and bar
       *[other] Notion open
    }
quote-notion-count = { INTEGER($quantity) } placed
quote-notion-count-open = Quantity open

### Draft declarations that block the current quote.

quote-block-pieces = Add draft pieces.
quote-block-targets = Declare garment points of measure.
quote-block-notions = Declare placed notions.
quote-block-issue = Set the style ID, issue version and date.
quote-block-references = Resolve the open geometry references in the draft.
quote-block-fabric = Assign fabric to { $name }.
quote-block-instructions = Add measurement instructions for { $name }.
quote-block-quantity = Set a positive cut quantity for { $name }.
quote-block-size = Set the size for { $name }.
quote-block-stitch = Specify the stitch type and density for { $name }.
quote-block-walk = Resolve the seam walk for { $name }.
quote-block-seam = Resolve the draft seam { $name }.
quote-block-notion = Check the notion and quantity for { $name }.
quote-block-draft = Review the draft declaration for { $field }.

### Viewport. Draft names and formatted lengths come from the engine.

viewport-controls = Viewport controls
viewport-zoom-out = Zoom out
viewport-zoom-in = Zoom in
viewport-fit = Fit pattern
viewport-measure-in = Measure in
viewport-region = Pattern viewport
viewport-annotations = Draft annotations
viewport-annotations-with-labels = Draft annotations. { $labels }
viewport-backend = Drawing backend
viewport-empty = Choose a saved StitchCAD project folder or image.
viewport-cut-outline = { $piece } · Cut outline
viewport-cut-vertex = { $piece } · Cut vertex
viewport-cut-edge = { $piece } · Cut edge · { $length }
viewport-cut-edge-unmeasured = { $piece } · Cut edge · { viewport-length-unavailable }
viewport-length-unavailable = Length unavailable
viewport-labels-omitted = Zoom in or enlarge the viewport to see the remaining labels.
viewport-no-cut-vertex = No cut vertex here.
viewport-no-cut-edge = No cut edge here.
viewport-action-failed = The viewport action failed.
viewport-movement-failed = The viewport movement failed.

### Project controls and storage.

project-open-folder = Open project folder
project-open-image = Open project image
project-save-image = Save project image
project-open-copy = Open browser copy
project-save-copy = Save browser copy
project-cancel-opening = Cancel opening
project-download-image = Download project image
project-name = Project
project-revision = Saved revision
project-pieces = Pieces
project-opening = Opening project…
project-opening-canceled = Project opening canceled.
project-preparing-image = Preparing project image…
project-image-ready = Project image ready to download.
project-opening-copy = Opening browser copy…
project-copy-empty = This browser profile has no saved project.
project-saving-copy = Saving browser copy…
project-copy-saved = Browser copy saved.
project-storage-unavailable = Browser storage is unavailable. Use a project image file.
project-storage-blocked = Close the other tabs using this browser copy and try again.
project-storage-aborted = Browser storage did not finish.
project-open-title = Open a project
project-folder-label = Project folder
project-open-button = Open
project-path-hint = Use a path relative to the StitchCAD checkout.
project-open-failed = The saved project could not be opened.
project-drawing-unavailable = Drawing unavailable. { $diagnostic }

### Draft piece inspection.

piece-list = Piece list
piece-heading = Draft pieces
piece-name = Piece
piece-size = Size
piece-cut-quantity = Cut
piece-layer = Assembly layer
piece-layer-open = Unspecified
piece-draft-labels = Draft label text
piece-labels-empty = This piece has no labels in the draft.
piece-cut-instructions = Cut instructions
piece-cutting-side = Cutting side
piece-face-up = Face up
piece-wrong-side-up = Wrong side up
piece-fabric-fold = Fabric fold
piece-on-fold = On { $edge }
piece-cut-flat = Cut flat
piece-mirroring = Mirroring
piece-single = Single
piece-mirrored-pairs = Mirrored pairs
piece-left-with = Left · paired with { $companion }
piece-right-with = Right · paired with { $companion }
piece-label-fabric = Label fabric
piece-colorway = Colorway
piece-cut-undeclared = This piece has no declared cut instructions.
piece-material-assignment = Material assignment
piece-material = Material
piece-material-revision = Revision
piece-material-source = Source
piece-material-unassigned = No material is assigned to this piece.
piece-project-revision = { $path } · revision { $revision }
piece-select-failed = The piece could not be selected.

### Grading controls, operations and downloads.

grade-heading = Grading
grade-base-size = Base size
grade-size-order = Declared size order
grade-no-size-set = This draft has no declared size set.
grade-regenerate = Regenerate from recipe
grade-with-rules = Grade with rules
grade-check-extremes = Check extreme sizes
grade-export-mode = Graded DXF mode
grade-mode-named = Named layers + rule file (R12)
grade-mode-numbered = Numbered layers + rule file (R13)
grade-mode-all = All size contours (R13)
grade-prepare-export = Prepare graded export
grade-regenerating = Regenerating each size from the recipe…
grade-regenerated = Recipe regeneration complete.
grade-rebuilding = Rebuilding each size with grade rules…
grade-rebuilt = Rule grading complete.
grade-checking-extremes = Checking the smallest and largest sizes…
grade-extremes-ready = Extreme-size report ready.
grade-export-preparing = Preparing graded export…
grade-export-empty = The graded export returned no files.
grade-export-download = Download { $file }
