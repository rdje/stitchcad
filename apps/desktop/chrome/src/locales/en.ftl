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
quote-order-heading = Order quantities
quote-order-hint = Enter garment counts by size. Leave a size blank to omit it.
quote-order-field = { $size } garments
quote-order-invalid = Enter a positive whole number for { $size }, or leave it blank.

### Quote review. INTEGER formats exact whole-number strings from the engine.

quote-ready = Quote ready for review
quote-needs-input = Quote pack needs input
quote-context = Design revision { $revision } · Per garment · Unapproved
quote-context-issued = { $style } · { $version } · { $date } · { quote-context }
quote-context-order = Design revision { $revision } · Includes order quantities · Unapproved
quote-context-order-issued = { $style } · { $version } · { $date } · { quote-context-order }
quote-order-row = { $size } · { INTEGER($quantity) } garments
quote-order-total = Total garments · { INTEGER($quantity) }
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
viewport-line-legend = Pattern lines
viewport-line-cut = Cut
viewport-line-sew = Sew
viewport-line-notch = Notch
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
viewport-panel-resize-failed = The details panel could not resize.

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
project-revision-caption = { $path } · revision { $revision }

### Draft piece inspection.

piece-list = Piece list
piece-heading = Draft pieces
piece-authored-heading = Authored draft pieces
piece-mirror-source = Mirror source
piece-name = Piece
piece-size = Size
piece-cut-quantity = Cut
piece-layer = Assembly layer
piece-layer-open = Unspecified
piece-draft-labels = Draft label text
piece-labels-empty = This piece has no labels in the draft.
piece-cut-instructions = Cut instructions
piece-cut-copies = Named cut copies
piece-cut-copy = { $name } · { $orientation }
piece-copy-authored = Authored
piece-copy-reflected = Reflected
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
grade-failed = The sizes could not be graded.
grade-export-save = Save graded export
grade-export-saving = Saving graded export…
grade-export-saved = Saved { INTEGER($count) } files in the project.
grade-export-save-failed = The graded export could not be saved.

### Grading result summaries. Exact lengths use decimal strings from the engine.

grade-extremes-heading = Checks by size
grade-comparison-heading = Comparison with recipe
grade-tolerances-heading = Tolerances
grade-findings-heading = Findings beyond tolerance
grade-derived-rules = Rules derived from this recipe.
grade-comparison-summary = { INTEGER($compared) } compared · { INTEGER($findings) } beyond tolerance
grade-not-compared = Sizes without a recipe comparison · { $sizes }
grade-bound-open = Open
grade-bound = { INTEGER($bound) } µm
grade-finding-line = { $size } · { $quantity } · { INTEGER($difference) } µm · { $class } · { $owner }
grade-extremes-summary = { $size } · { INTEGER($checks) } checks · { INTEGER($failed) } failed · { INTEGER($open) } without limits
grade-check-line = { grade-check-name } · { grade-check-verdict }
grade-check-name =
    { $check ->
        [declared_domain] declared domain
        [offset_validity] offset validity
        [minimum_curvature_radius] minimum curvature radius
        [bounding_box_against_fabric] bounding box against fabric
        [seam_differential_against_ease] seam differential against ease
        [notch_spacing] notch spacing
        [dart_intake_against_maximum] dart intake against maximum
        [finished_dimension] finished dimension
       *[other] { $check }
    }
grade-check-verdict =
    { $verdict ->
        [holds] Passed
        [fails] Failed
        [no_limit] No limit declared
       *[other] { $verdict }
    }
grade-check-detail = { $class } · { $detail }
grade-reader = Source · { $reader }
grade-size-rebuilt = { $size } · Rebuilt
grade-size-regenerated = { $size } · Regenerated
grade-size-defects = { $size } · Seam defects { INTEGER($count) }
grade-size-conflicts = { $size } · Fixed contour conflicts { INTEGER($count) }
grade-size-digest = SHA-256 { $digest }
grade-conflict-line = { $contour } is fixed at { INTEGER($sample) } µm. This size measures { INTEGER($measured) } µm.
grade-seam-line = { $seam } · { grade-seam-finding }
grade-seam-finding =
    { $finding ->
        [matches] Matches
        [declared_ease] Declared ease
        [defect] Defect
       *[other] { $finding }
    }
grade-no-seams = No seams declared.
grade-extremes-result = Extreme-size checks · revision { $revision }
grade-rules-result = Rule results · revision { $revision }
grade-recipe-result = Recipe results · revision { $revision }

### Draft export controls.

draft-export-format = Draft format
draft-pattern-json = Pattern JSON
draft-dxf-cut = DXF cut contours
draft-profile-dxf = Factory Profile DXF
draft-profile-hpgl = Factory Profile HPGL
draft-profile-pdf = Factory Profile PDF
draft-pdf-a0 = PDF A0
draft-pdf-a3 = PDF A3 tiled
draft-pdf-a4 = PDF A4 tiled
draft-profile-edition = Factory Profile edition
draft-notch-dimensions = Notch dimensions
draft-no-bound-notches = No bound notches
draft-notch-sample = Sample
draft-notch-production = Production
draft-roll-width = Usable roll width (mm)
draft-paper-layout = Paper layout
draft-paper-a0 = A0
draft-paper-a0-tiled = A0 tiled
draft-paper-a3-tiled = A3 tiled
draft-paper-a4-tiled = A4 tiled
draft-export-replace = Replace the existing draft
draft-export-profile-empty = Save a Factory Profile edition to use this format.
draft-prepare-export = Prepare export
draft-download-record = Download record
draft-choose-edition = Choose an edition
draft-edition-choice = { $profile } · { $version }
draft-roll-width-invalid = Enter a positive roll width in millimetres with up to three decimal places.
draft-load-editions = Loading saved Factory Profile editions…
draft-export-preparing = Preparing export…
draft-export-empty = The export returned no file.
download-file = Download { $file }
draft-format-named-dxf = Named-layer DXF
draft-format-hpgl = HPGL
draft-format-pdf-preview = PDF preview
draft-load-editions-failed = Saved editions could not be loaded.
draft-save-failed = The draft could not be saved.
draft-export-title = Factory Profile draft export
draft-save = Save draft
draft-saving = Saving draft…
draft-saved = Saved the draft and its record in the project.
draft-open-export = Export draft

production-check = Check production inputs
production-preview = Preview production manifest
production-cancel-check = Cancel production check
production-cancel-preview = Cancel manifest preview
production-checking = Checking production inputs and geometry…
production-previewing = Previewing the production manifest…
production-check-canceled = Production check canceled.
production-preview-canceled = Manifest preview canceled.
production-check-region = Production check
production-preview-region = Production manifest preview
production-check-blocked = Production check blocked
production-preview-blocked = Manifest preview blocked
production-checked = Production inputs checked · Unapproved
production-previewed = Production manifest preview · Unapproved
production-profile = Factory Profile
production-field = Field
production-artifact-digests = Artifact digests
production-profile-digest = Profile digest
production-artifact-digest = { INTEGER($bytes) } bytes · { $digest }
production-design-revision = Design revision
production-package-completeness = Package completeness
production-package-pending = Pending
production-dependencies = Open production dependencies
production-design-source = Design { $id } · revision { $revision }
production-profile-source = Factory Profile { $profile } · { $version }
production-disposition =
    { $disposition ->
        [block] Blocks release
        [badge] Carries a notice
       *[other] { $disposition }
    }
production-all-manifest-fields = All manifest fields
production-check-failed = The production inputs could not be checked.
production-preview-failed = The production manifest could not be previewed.
production-canceling-check = Canceling production check…
production-canceling-preview = Canceling manifest preview…
production-cancel-check-failed = The production check could not be canceled.
production-cancel-preview-failed = The manifest preview could not be canceled.

candidate-prepare = Prepare release candidate
candidate-add = Add to release candidate
candidate-update = Update candidate target
candidate-targets = Selected release targets
candidate-prepare-selected = Prepare selected targets
candidate-downloads = Release candidate downloads
candidate-remove = Remove
candidate-remove-target = Remove { $format } from the candidate
candidate-preparing = Preparing the release candidate…
candidate-blocked = Release candidate blocked
candidate-prepared = Release candidate prepared · Unapproved
candidate-digest = Candidate SHA-256
candidate-manifest-path = Manifest in project
candidate-region = Release candidate
candidate-format-named-dxf = Named DXF
candidate-format-pdf = PDF
candidate-usable-width = { $width } mm usable
candidate-prepare-failed = The release candidate could not be prepared.

profile-heading = Factory Profile
profile-setup-intro = Set up a single-size named-layer DXF draft.
profile-setup-preview = Preview profile
profile-setup-save = Save reviewed edition
profile-setup-loading = Loading Factory Profile questions…
profile-setup-previewing = Preparing Factory Profile preview…
profile-setup-preview-ready = Factory Profile preview ready.
profile-setup-saving = Saving Factory Profile edition…
profile-setup-saved-image = Saved in this project image · { $path }
profile-setup-saved-folder = Saved
profile-setup-load-failed = The Factory Profile questions could not be loaded.
profile-setup-preview-failed = The Factory Profile could not be previewed.
profile-setup-save-failed = The Factory Profile edition could not be saved.
profile-saving = Saving project changes…

profile-editions = Saved editions
profile-editions-edition = Edition
profile-editions-view = View edition
profile-editions-empty = No saved Factory Profile editions.
profile-editions-diagnostics = Edition diagnostics
profile-editions-saved = Saved edition
profile-editions-reading = Reading Factory Profile edition…
profile-editions-ready = Saved Factory Profile edition ready.
profile-editions-read-failed = The selected edition could not be read.

profile-review-receiver = { $vendor } { $product } · { $versions }
profile-review-unknown = Unknown
profile-review-assumed = Assumed
profile-review-preference = Preference
profile-review-choice = Solver choice
profile-review-default = Default { $value }
profile-review-allowed = Allowed values { $values }
profile-review-source = Source { $source }
profile-review-evidence = Evidence { $ids }
profile-review-rules-order = Rules in order
profile-review-rules-region = Rules in this edition
profile-review-rules-empty = No rules in this edition
profile-review-targets = Accepted targets · { $targets }
profile-review-no-targets = Accepted targets · None

profile-uncertainty = Uncertainty and evidence
profile-uncertainty-region = Profile uncertainty and evidence
profile-uncertainty-reading = Reading profile uncertainty…
profile-uncertainty-empty = There are no declared fields in this edition.
profile-uncertainty-field =
    { $field } · { $state ->
        [known] Known
        [unknown] Open
        [assumed] { profile-review-assumed }
        [preference] { profile-review-preference }
        [choice] { profile-review-choice }
       *[other] { $state }
    }
profile-uncertainty-value = Value
profile-uncertainty-default = Offered default
profile-uncertainty-allowed = Allowed values
profile-uncertainty-resolution = Resolution
profile-uncertainty-ask = Ask a person
profile-uncertainty-effect = Artifact effect
profile-uncertainty-provenance = Provenance
profile-uncertainty-citations = Citations
profile-uncertainty-no-observations = No observations in this edition’s receiver and artifact scope.
profile-evidence-accepted = Accepted
profile-evidence-rejected = Rejected
profile-evidence-inconclusive = Inconclusive
profile-evidence-active = Active
profile-evidence-superseded = Superseded
profile-evidence-withdrawn = Withdrawn
profile-evidence-conflicting = Conflicting
profile-evidence-claim = { $badge } · Observed { $value } · { $vendor } { $product } { $version }
profile-evidence-edition = Observed edition
profile-evidence-matches = Matches saved value or choice
profile-evidence-yes = Yes
profile-evidence-no = No
profile-evidence-target = Artifact target
profile-evidence-receiver = Receiver
profile-evidence-import = Import settings
profile-evidence-procedure = Procedure
profile-evidence-ledger = Project ledger
profile-evidence-observations = Observations in this claim
profile-uncertainty-loading = Loading uncertainty and evidence…
profile-uncertainty-load-failed = The edition’s uncertainty could not be loaded.

profile-format-heading = Format inputs
profile-format-empty = No format checks are available for this edition’s targets.
profile-format-target = Target
profile-format-stage = Stage
profile-format-stage-option =
    { $stage ->
        [draft] Draft
        [preview] Preview
        [production] Production check
       *[other] { $stage }
    }
profile-format-check = Check format inputs
profile-format-checking = Checking format inputs…
profile-format-result = Format input decisions
profile-format-field =
    { $field } · { $disposition ->
        [permit] Permitted
        [badge] Badge required
        [sidecar] Export notes required
        [block] Blocked
       *[other] { $disposition }
    }
profile-format-resolution =
    { $resolution ->
        [ask_human] { profile-uncertainty-ask }
        [solve_choice] Solver choice for the drawing
       *[other] { $resolution }
    }
profile-format-preference = Include its provenance
profile-format-inspect = Inspect field
profile-format-inspect-field = Inspect { $field }
profile-format-check-failed = The format inputs could not be checked.

profile-parameter-edit = Edit parameters
profile-parameter-region = Parameter change
profile-parameter-empty = No editable fields are available.
profile-parameter-field = Parameter
profile-parameter-state = Answer state
profile-parameter-known = Known
profile-parameter-saved = Saved fields
profile-parameter-add = Add a field
profile-parameter-loading = Loading Factory Profile fields…
profile-parameter-load-failed = The Factory Profile fields could not be loaded.
profile-parameter-no-default = No default
profile-parameter-choose-value = Choose a value
profile-parameter-project-policy = Use the project policy
profile-parameter-block-release = Blocks release
profile-parameter-block-all = Blocks all artifacts
profile-parameter-preference-source = Source of preference
profile-parameter-clear-evidence = Clear this field’s evidence references for the proposed edition
profile-domain-limit = Restrict allowed values
profile-domain-order = Allowed values in solver order
profile-domain-value = Value to allow
profile-domain-number = Number to allow
profile-domain-add = Add
profile-domain-earlier = Earlier
profile-domain-later = Later
profile-domain-remove = Remove
profile-domain-move-earlier = Move { $value } earlier
profile-domain-move-later = Move { $value } later
profile-domain-remove-value = Remove { $value }
profile-notch-shape = Shape
profile-notch-depth = Depth ({ "mm" })
profile-notch-width = Width ({ "mm" }, optional)
profile-notch-sample = Sample value ({ "mm" })
profile-notch-sample-hint = Stored in the profile. Sample-room exports use the depth in Sample notch.
profile-notch-choose-default = Choose a shape for the default
profile-notch-choose = Choose a shape
profile-shrinkage-x = { "X" } shrinkage (%)
profile-shrinkage-y = { "Y" } shrinkage (%)
profile-change-edition = Next edition
profile-change-preview = Preview change
profile-change-proposed = Proposed edition
profile-change-checks = Constraint checks
profile-change-save = Save reviewed change
profile-change-checking = Checking the proposed Factory Profile edition…
profile-change-ready = Proposed Factory Profile edition ready.
profile-change-saving = Saving the reviewed Factory Profile change…
profile-change-preview-failed = The profile change could not be previewed.
profile-change-save-failed = The reviewed profile change could not be saved.

profile-target-edit = Edit accepted targets
profile-target-region = Accepted target change
profile-target-choices = Accepted targets
profile-target-loading = Loading accepted artifact targets…

profile-rule-order-edit = Edit saved rules
profile-rule-order-region = Saved rule change
profile-rule-order-keep = Rules to keep
profile-rule-order-earlier = Move earlier
profile-rule-order-later = Move later
profile-rule-order-move-earlier = Move { $rule } earlier
profile-rule-order-move-later = Move { $rule } later

profile-requirement-add = Add a rule
profile-requirement-region = New Factory Profile rule
profile-requirement-name = Rule name
profile-requirement-field = Field
profile-requirement-value = Required value
profile-requirement-comparison = Comparison
profile-requirement-at-most = At most
profile-requirement-at-least = At least
profile-requirement-limit = Limit ({ "mm" })
profile-requirement-scope = Applies to
profile-requirement-whole = Whole profile
profile-requirement-source = Source
profile-requirement-loading = Loading choices for the new rule…

profile-constraint-verdict =
    { $target ->
        [dxf-aama-named] Named-layer { "DXF" }
        [dxf-astm-num-r13] Numbered-layer { "DXF" }
        [plt] { "HPGL" }
        [pdf-a0] { "PDF" }
       *[profile] Profile
    } · { $outcome ->
        [satisfied] Constraints satisfied
        [proven_unsatisfiable] Constraint conflict
        [unknown] Result unknown
        [numerically_failed] Numeric check failed
       *[unavailable] Check unavailable
    }

profile-citation-edit = Edit evidence citations
profile-citation-region = Evidence citations
profile-citation-field = Field
profile-citation-empty = No matching observations for this field.
profile-citation-choices = Observations to cite
profile-citation-choose-field = Choose a field
profile-citation-reading = Loading matching observations…
profile-citation-read-failed = The matching observations could not be loaded.
profile-citation-withdraw = Withdraw
profile-citation-withdraw-observation = Withdraw observation { $id }
profile-citation-observation =
    { $status ->
        [active] { profile-evidence-active }
        [superseded] { profile-evidence-superseded }
        [revoked] { profile-evidence-withdrawn }
       *[other] { $status }
    } · { $result ->
        [accepted] { profile-evidence-accepted }
        [rejected] { profile-evidence-rejected }
        [inconclusive] { profile-evidence-inconclusive }
       *[other] { $result }
    } · Observed { $value } · { $receiver } · { $target } · { $observer } · { $date } · { $procedure }

profile-observation-record = Record an observation
profile-observation-region = New evidence observation
profile-observation-id = Observation ID
profile-observation-value = Observed value
profile-observation-receiver = Exact receiver version
profile-observation-settings = Import settings ({ "JSON" })
profile-observation-artifacts = Artifact paths and { "SHA-256" } digests ({ "JSON" })
profile-observation-observer = Observer
profile-observation-date = Date
profile-observation-result = Recorded result
profile-observation-choose-result = Choose a result
profile-observation-supersedes-optional = Supersedes observation ID (optional)
profile-observation-supersedes = Supersedes
profile-observation-preview = Preview observation
profile-observation-proposal = Proposed observation
profile-observation-proposed = Proposed observation · { $id }
profile-observation-checking = Checking the proposed observation…
profile-observation-review-missing = The observation preview returned no review token.
profile-observation-preview-failed = The observation could not be previewed.
profile-observation-ready = Proposed observation ready.
profile-observation-save = Save reviewed observation
profile-observation-saving = Saving the reviewed observation…
profile-observation-save-failed = The reviewed observation could not be saved.
profile-observation-saved = Observation saved in this project image · { $path }
profile-observation-loading = Loading fields for the observation…
profile-observation-hint-length = Millimetres, for example 1500.25.
profile-observation-hint-pair = A { "JSON" } pair, for example { "[\"-0.8\", \"1.25\"]" }.
profile-observation-hint-notch = A { "JSON" } record with the notch code and dimensions.
profile-observation-hint-pens = A { "JSON" } object with registered pen functions and numbers.

profile-withdrawal-record = Withdraw an observation
profile-withdrawal-region = Evidence withdrawal
profile-withdrawal-id = New withdrawal ID
profile-withdrawal-reason = Reason
profile-withdrawal-preview = Preview withdrawal
profile-withdrawal-proposal = Proposed withdrawal
profile-withdrawal-proposed = Proposed withdrawal · { $id }
profile-withdrawal-subject = Observation to withdraw
profile-withdrawal-requester = Requested by
profile-withdrawal-date = Withdrawal date
profile-withdrawal-checking = Checking the proposed withdrawal…
profile-withdrawal-review-missing = The withdrawal preview returned no review token.
profile-withdrawal-preview-failed = The withdrawal could not be previewed.
profile-withdrawal-ready = Proposed withdrawal ready.
profile-withdrawal-save = Save reviewed withdrawal
profile-withdrawal-saving = Saving the reviewed withdrawal…
profile-withdrawal-save-failed = The reviewed withdrawal could not be saved.
profile-withdrawal-saved = Withdrawal saved in this project image · { $path }
