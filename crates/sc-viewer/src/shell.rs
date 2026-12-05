//! The dev shell's logic: what a viewer and editor does, with no drawing in it, so it runs and is tested without a browser.
//!
//! Every edit is a step of the same grammar a session file uses, handed to the same command bus, and recorded. The recording
//! replays through the command-line program to the same result, which is the proof that this has no other way to change a Design.
//! Looking around changes nothing and records nothing. A page only forwards events to this and draws the lines it returns.
use sc_cli::profile_setup::{
    edition_for_display, parse_observation_editor_input, parse_parameter_editor_input,
    ObservationReview, ParameterReview, WithdrawalReview,
};
use sc_cli::{
    extreme_size_preview, grade_rule_preview, piece_material_preview, regeneration_preview,
    saved_session_opening, Failure, Running,
};
use sc_store::{parse, sha256_hex, FilePath, MemoryRepository, Repository, RepositoryError, Value};
use sc_viewport::{
    pick, snap_within, DisplayUnit, PatternScene, Point, Selection, View, ViewError,
};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// How the shell reaches each step a session can take. The book prints this table, and a test holds the two together.
pub const COVERAGE: [(&str, &str); sc_cli::STEPS.len()] = [
    (
        "evaluate",
        "On opening and after every edit, for the values panel",
    ),
    (
        "preview",
        "Not offered: an edit here is applied and can be undone",
    ),
    (
        "closures",
        "Not offered yet: the viewer shows a dart's legs and not what closing it does",
    ),
    ("walk", "Available through the API and MCP"),
    ("plant_balance_notch", "Available through the API and MCP"),
    ("true_seam", "Available through the API and MCP"),
    (
        "edit_edge",
        "Not offered yet: the viewer does not name a piece's edges",
    ),
    (
        "regenerate",
        "Regenerate from recipe in the browser Grading panel",
    ),
    ("grade", "Grade with rules in the browser Grading panel"),
    (
        "check_extremes",
        "Check extreme sizes in the browser Grading panel",
    ),
    (
        "export_graded",
        "Prepare graded export in the browser Grading panel",
    ),
    (
        "references",
        "Not offered yet: the viewer does not name a piece's edges",
    ),
    (
        "repair_reference",
        "Not offered yet: the viewer does not name a piece's edges",
    ),
    ("change", "A measurement field"),
    ("undo", "The Undo button"),
    ("redo", "The Redo button"),
    (
        "solve",
        "Not offered: nothing in the shell states a constraint yet",
    ),
    (
        "render",
        "Not offered: it draws the schematic that predates drafting",
    ),
    ("draft", "On opening and after every edit"),
    (
        "inspect_draft_pieces",
        "Piece list when a saved drawing is unavailable",
    ),
    ("export_pattern", "The export buttons"),
    (
        "check_profile_release",
        "The Check production inputs button",
    ),
    (
        "preview_release_manifest",
        "Available through the API and MCP",
    ),
    ("preview_quote_pack", "The Preview quote pack button"),
    ("export_quote_pack", "The Save quote pack button"),
    ("prepare_release", "Available through the API and MCP"),
    (
        "export",
        "Not offered: it writes the schematic that predates drafting",
    ),
    (
        "stage_profile",
        "Save reviewed edition in the browser's Factory Profile panel",
    ),
    (
        "stage_profile_observation",
        "Save reviewed observation in the browser's Factory Profile panel",
    ),
    (
        "stage_profile_withdrawal",
        "Save reviewed withdrawal in the browser's Factory Profile panel",
    ),
    ("preview_profile_share", "Available through the API and MCP"),
    ("prepare_profile_share", "Available through the API and MCP"),
    (
        "save",
        "Save project image, exports, reviewed editions and evidence",
    ),
    ("reopen", "The Reopen button"),
];

/// Fixed-point pixels: a coordinate crosses to the page as a whole number of these per pixel, because a session's text has no fractions.
pub const PIXEL_UNITS: i64 = 256;

// The zooms a wheel steps through, relative to 4 pixels per millimetre. Each is exact, so zooming back returns exactly.
const LADDER: [(i64, i64); 27] = [
    (1, 100),
    (1, 64),
    (1, 50),
    (1, 40),
    (1, 32),
    (1, 25),
    (1, 20),
    (1, 16),
    (1, 12),
    (1, 10),
    (1, 8),
    (1, 6),
    (1, 5),
    (1, 4),
    (1, 3),
    (1, 2),
    (2, 3),
    (1, 1),
    (3, 2),
    (2, 1),
    (3, 1),
    (4, 1),
    (5, 1),
    (8, 1),
    (10, 1),
    (20, 1),
    (40, 1),
];
const PIXELS_PER_MILLIMETRE: i64 = 4;
const MICROMETRES_PER_MILLIMETRE: i64 = 1000;
const FIT_MARGIN: i64 = 16;
// How near a click must be, in pixels.
const PICK_REACH: u32 = 8;

// One handle to the project, shared between the store inside the session and the shell that reads an export back.
#[derive(Clone, Debug, Default)]
struct Shared(Rc<RefCell<MemoryRepository>>);

impl Repository for Shared {
    fn read(&self, path: &FilePath) -> Result<Option<Vec<u8>>, RepositoryError> {
        self.0.borrow().read(path)
    }
    fn write(&mut self, path: &FilePath, bytes: &[u8]) -> Result<(), RepositoryError> {
        self.0.borrow_mut().write(path, bytes)
    }
    fn rename(&mut self, from: &FilePath, to: &FilePath) -> Result<(), RepositoryError> {
        self.0.borrow_mut().rename(from, to)
    }
    fn remove(&mut self, path: &FilePath) -> Result<(), RepositoryError> {
        self.0.borrow_mut().remove(path)
    }
    fn list(&self) -> Result<Vec<FilePath>, RepositoryError> {
        self.0.borrow().list()
    }
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn number(value: usize) -> Value {
    Value::Int(i64::try_from(value).unwrap_or(i64::MAX))
}

fn cut_copies_by_piece(draft: &Value) -> Option<BTreeMap<String, Vec<Value>>> {
    let draft = draft.as_object()?;
    let model = draft.get("published_model")?.as_object()?;
    if model.get("state")?.as_text()? != "known" {
        return None;
    }
    let names: BTreeMap<_, _> = draft
        .get("pieces")?
        .as_list()?
        .iter()
        .filter_map(|row| {
            let piece = row.as_object()?;
            Some((piece.get("id")?.as_text()?, piece.get("name")?.as_text()?))
        })
        .collect();
    let mut copies = BTreeMap::<_, Vec<_>>::new();
    for row in model.get("copies")?.as_list()? {
        let piece_id = row.as_object()?.get("piece_id")?.as_text()?;
        if let Some(name) = names.get(piece_id) {
            copies
                .entry((*name).to_owned())
                .or_default()
                .push(row.clone());
        }
    }
    Some(copies)
}

// A step's own diagnostic, as the status line says it.
fn said(failure: &Failure) -> String {
    let value = failure.to_value();
    value
        .as_object()
        .and_then(|fields| fields.get("message"))
        .and_then(Value::as_text)
        .unwrap_or("the step failed")
        .to_owned()
}

fn step_named(name: &str) -> Value {
    let mut fields = BTreeMap::new();
    fields.insert("do".to_owned(), text(name));
    Value::Object(fields)
}

fn export_file(path: &str, bytes: &[u8]) -> BTreeMap<String, Value> {
    BTreeMap::from([
        ("path".to_owned(), text(path)),
        ("sha256".to_owned(), Value::Text(sha256_hex(bytes))),
        ("hex".to_owned(), Value::Text(super::to_hex(bytes))),
    ])
}

#[derive(Debug)]
enum Exported {
    Draft(Value),
    Graded(Vec<Value>),
}

/// A session open in the shell.
#[derive(Debug)]
pub struct Shell {
    running: Running<Shared>,
    disk: Shared,
    opening: BTreeMap<String, Value>,
    draft_step: Option<Value>,
    authored_draft: Option<Value>,
    recorded: Vec<Value>,
    bindings: Value,
    scene: PatternScene,
    view: View,
    rung: usize,
    size: (i64, i64),
    selected: Option<Selection>,
    measurement_unit: DisplayUnit,
    status: String,
    failed: bool,
    exported: Option<Exported>,
    reviewed_parameter: Option<ParameterReview>,
    reviewed_observation: Option<ObservationReview>,
    reviewed_withdrawal: Option<WithdrawalReview>,
}

impl Shell {
    /// Opens a session file. Its `draft` step is what the shell redraws with, and the file's other steps are not run.
    ///
    /// # Errors
    /// The session is malformed, has no `draft` step, or does not draft.
    pub fn open(session: &str, size: (i64, i64)) -> Result<Self, String> {
        let parsed = parse(session).map_err(|error| format!("the session: {error}"))?;
        let mut opening = parsed
            .as_object()
            .ok_or("a session must be an object")?
            .clone();
        let steps = opening
            .remove("steps")
            .and_then(|steps| steps.as_list().map(<[Value]>::to_vec))
            .ok_or("a session must list steps")?;
        let is_draft = |step: &&Value| {
            step.as_object()
                .and_then(|fields| fields.get("do"))
                .and_then(Value::as_text)
                == Some("draft")
        };
        let draft_step = steps
            .iter()
            .find(is_draft)
            .ok_or("the shell draws a session's draft step, and this one has none")?
            .clone();
        let mut shell = Self::from_opening(opening, Shared::default(), Some(draft_step), size)?;
        shell.redraw().map_err(|failure| said(&failure))?;
        shell.fit().map_err(|error| error.to_string())?;
        Ok(shell)
    }

    /// Opens a saved project image at its saved revision and redraws its declared pattern.
    /// An undrawable project still opens with a drawing diagnostic in its state.
    ///
    /// # Errors
    /// The canvas dimensions are invalid or the saved project cannot be read.
    pub fn open_project(image: &str, size: (i64, i64)) -> Result<Self, String> {
        let is_canvas_size = |side: i64| (1..=i64::from(i32::MAX)).contains(&side);
        if !is_canvas_size(size.0) || !is_canvas_size(size.1) {
            return Err("The canvas dimensions must be positive 32-bit integers.".to_owned());
        }
        let disk = Shared(Rc::new(RefCell::new(super::image_from_text(image)?)));
        let opening = saved_session_opening(disk.clone()).map_err(|failure| said(&failure))?;
        let mut shell = Self::from_opening(opening, disk, None, size)?;
        shell
            .issue(&step_named("reopen"))
            .map_err(|failure| said(&failure))?;
        match shell.redraw() {
            Ok(()) => shell.fit().map_err(|error| error.to_string())?,
            Err(failure) => {
                shell.authored_draft = shell
                    .issue(&step_named("inspect_draft_pieces"))
                    .ok()
                    .and_then(|record| record.as_object()?.get("result").cloned());
                shell.say(format!("Drawing unavailable. {}", said(&failure)), true);
            }
        }
        Ok(shell)
    }

    /// Saves the current project through the command bus and returns its canonical image.
    ///
    /// # Errors
    /// The save command refused the project or could not commit it.
    pub fn save_project_image(&mut self) -> Result<String, String> {
        self.issue(&step_named("save"))
            .map_err(|failure| said(&failure))?;
        Ok(super::image_to_text(&self.disk.0.borrow()))
    }

    /// Copies the current drawing's project image for an independent worker.
    ///
    /// # Errors
    /// The current project cannot be represented as an image.
    pub fn project_snapshot_image(&self) -> Result<String, String> {
        let project = self
            .running
            .project_snapshot()
            .map_err(|failure| said(&failure))?;
        super::project_to_image(&project)
    }

    /// Validates and saves a Factory Profile edition in the open project image.
    ///
    /// # Errors
    /// The profile was refused or the project image could not save it.
    pub fn save_factory_profile(&mut self, profile: Value) -> Result<String, String> {
        let stage = Value::Object(BTreeMap::from([
            ("do".to_owned(), text("stage_profile")),
            ("profile".to_owned(), profile),
        ]));
        let receipt = self
            .running
            .save_profile_edition(&stage)
            .map_err(|failure| {
                let setup = sc_cli::profile_setup::messages();
                sc_cli::profile_setup::save_error_key(failure.code())
                    .and_then(|key| sc_cli::profile_setup::render(setup.as_ref()?, key, None))
                    .unwrap_or_else(|| said(&failure))
            })?;
        self.recorded.extend([stage, step_named("save")]);
        let path = receipt
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_text)
            .ok_or_else(|| "The Factory Profile save returned no path.".to_owned())?;
        Ok(path.to_owned())
    }

    /// Lists checked private Factory Profile editions in the open project image.
    ///
    /// # Errors
    /// The evidence ledger could not be read.
    pub fn list_profile_editions(&self) -> Result<Value, String> {
        self.running
            .list_profile_editions()
            .map_err(|failure| said(&failure))
    }

    /// Reads one checked private Factory Profile edition in the open project image.
    ///
    /// # Errors
    /// The edition or its evidence could not be verified.
    pub fn read_profile_edition(&self, profile_id: &str, version: &str) -> Result<Value, String> {
        self.running
            .read_profile_edition(profile_id, version)
            .map(|profile| sc_cli::profile_setup::saved_edition_for_display(&profile))
            .map_err(|failure| said(&failure))
    }

    /// Reads the scoped uncertainty report and preserves exact numbers for display.
    /// # Errors
    /// The ledger or pinned edition could not be verified.
    pub fn inspect_profile_uncertainty(
        &self,
        profile_id: &str,
        version: &str,
    ) -> Result<Value, String> {
        self.running
            .inspect_profile_uncertainty(profile_id, version)
            .map(edition_for_display)
            .map_err(|failure| said(&failure))
    }

    /// Reads the required format properties and policy for the requested artifact stage.
    /// # Errors
    /// The pin, target, stage or required format fields could not be verified.
    pub fn inspect_profile_format_policy(
        &self,
        profile_id: &str,
        version: &str,
        target: &str,
        stage: &str,
    ) -> Result<Value, String> {
        self.running
            .inspect_profile_format_policy(profile_id, version, target, stage)
            .map(edition_for_display)
            .map_err(|failure| said(&failure))
    }

    /// Checks the current drawing against a saved profile and production writer settings.
    /// # Errors
    /// The request is malformed or the command returned no report.
    pub fn check_profile_production(&mut self, request: Value) -> Result<Value, String> {
        self.production_review("check_profile_release", request)
    }

    /// Previews the manifest fields and open production dependencies without staging files.
    /// # Errors
    /// The request is malformed or the manifest could not be returned.
    pub fn preview_production_manifest(&mut self, request: Value) -> Result<Value, String> {
        self.production_review("preview_release_manifest", request)
    }

    /// Reads the per-garment quote pack and its open fields without staging files.
    /// # Errors
    /// The command returned no report.
    pub fn preview_quote_pack(&mut self) -> Result<Value, String> {
        Self::production_response(self.issue(&step_named("preview_quote_pack")))
    }

    /// Previews a quote with optional order quantities without staging files.
    /// # Errors
    /// The request is malformed or the command returned no report.
    pub fn preview_quote_pack_request(&mut self, request: Value) -> Result<Value, String> {
        let step = Self::quote_step("preview_quote_pack", request)?;
        Self::production_response(self.issue(&step))
    }

    /// Saves both files of a checked quote and reads back their verified bytes.
    /// # Errors
    /// The command returned an incomplete receipt or a saved file could not be verified.
    pub fn save_quote_pack(&mut self) -> Result<Value, String> {
        self.save_quote_step(step_named("export_quote_pack"))
    }

    /// Saves both files of a checked quote with optional order quantities.
    /// # Errors
    /// The request is malformed or the saved files could not be verified.
    pub fn save_quote_pack_request(&mut self, request: Value) -> Result<Value, String> {
        self.save_quote_step(Self::quote_step("export_quote_pack", request)?)
    }

    fn quote_step(command: &str, request: Value) -> Result<Value, String> {
        let Value::Object(mut fields) = request else {
            return Err("Quote settings must be an object.".to_owned());
        };
        fields.insert("do".to_owned(), text(command));
        Ok(Value::Object(fields))
    }

    fn save_quote_step(&mut self, step: Value) -> Result<Value, String> {
        let result = self.running.save_quote_pack(&step);
        if result.is_ok() {
            self.recorded.extend([step, step_named("save")]);
        }
        let Value::Object(mut response) = Self::production_response(result)? else {
            return Err("The quote save returned no response.".to_owned());
        };
        if let Some(report) = response.get("report").and_then(Value::as_object) {
            let files = [("path", "sha256"), ("document_path", "document_sha256")]
                .into_iter()
                .map(|(path_key, digest_key)| {
                    let path = report
                        .get(path_key)
                        .and_then(Value::as_text)
                        .ok_or("The quote save returned no file path.")?;
                    let bytes = self
                        .exported_bytes(path)
                        .ok_or_else(|| format!("{path} is missing from the saved project."))?;
                    let file = export_file(path, &bytes);
                    if file.get("sha256") != report.get(digest_key) {
                        return Err(format!("{path} differs from the saved quote receipt."));
                    }
                    Ok(Value::Object(file))
                })
                .collect::<Result<Vec<_>, String>>()?;
            response.insert("files".to_owned(), Value::List(files));
        }
        Ok(Value::Object(response))
    }

    /// Prepares and saves an unapproved release candidate in the open project image.
    /// # Errors
    /// The request is malformed or the preparation returned no receipt.
    pub fn prepare_release_candidate(&mut self, request: Value) -> Result<Value, String> {
        let step = Self::production_step("prepare_release", request)?;
        let result = self.running.save_release_candidate(&step);
        if result.is_ok() {
            self.recorded.extend([step, step_named("save")]);
        }
        Self::production_response(result)
    }

    /// Lists a verified candidate's files without changing the open project.
    /// # Errors
    /// The selected candidate cannot be verified in the project image.
    pub fn release_candidate_files(&self, digest: &str) -> Result<Value, String> {
        let files = self
            .running
            .release_candidate_files(digest)
            .map_err(|failure| said(&failure))?;
        Ok(Value::List(
            files
                .into_iter()
                .map(|(path, bytes)| Value::Object(export_file(path.as_str(), bytes)))
                .collect(),
        ))
    }

    fn production_review(&mut self, command: &str, request: Value) -> Result<Value, String> {
        let step = Self::production_step(command, request)?;
        Self::production_response(self.issue(&step))
    }

    fn production_step(command: &str, request: Value) -> Result<Value, String> {
        let Value::Object(mut fields) = request else {
            return Err("Choose a target and saved Factory Profile edition.".to_owned());
        };
        let candidate_list = command == "prepare_release" && fields.contains_key("artifacts");
        if !candidate_list
            && fields.keys().any(|field| {
                !matches!(
                    field.as_str(),
                    "target" | "factory_profile" | "roll_width_um" | "layout"
                )
            })
        {
            return Err("Choose a target, a saved edition and its writer settings.".to_owned());
        }
        fields.insert("do".to_owned(), text(command));
        Ok(Value::Object(fields))
    }

    fn production_response(result: Result<Value, Failure>) -> Result<Value, String> {
        let (key, value) = match result {
            Ok(Value::Object(mut receipt)) => (
                "report",
                edition_for_display(
                    receipt
                        .remove("result")
                        .ok_or("The production command returned no report.")?,
                ),
            ),
            Ok(_) => return Err("The production command returned no report.".to_owned()),
            Err(failure) => ("diagnostic", failure.to_value()),
        };
        Ok(Value::Object(BTreeMap::from([(key.to_owned(), value)])))
    }

    /// Lists the matching evidence for a saved field, preserving exact numbers for display.
    /// # Errors
    /// The ledger, edition or field could not be verified.
    pub fn list_profile_evidence(
        &self,
        profile_id: &str,
        version: &str,
        field: &str,
    ) -> Result<Value, String> {
        self.running
            .list_profile_evidence(profile_id, version, field)
            .map(edition_for_display)
            .map_err(|failure| said(&failure))
    }

    /// Validates a proposed observation from the browser form against the saved edition.
    /// # Errors
    /// The form, observation scope or ledger could not be verified.
    pub fn preview_profile_observation(&mut self, input: &[u8]) -> Result<Value, String> {
        self.reviewed_observation = None;
        let text = std::str::from_utf8(input).map_err(|error| error.to_string())?;
        let args = parse_observation_editor_input(text)?;
        let proposal = self
            .running
            .preview_profile_observation(&args)
            .map_err(|failure| said(&failure))?;
        let (review, display) = ObservationReview::from_preview(proposal)
            .ok_or("The observation preview is incomplete.")?;
        self.reviewed_observation = Some(review);
        Ok(display)
    }

    /// Checks a proposed withdrawal and displays it with the original observation.
    /// # Errors
    /// The withdrawal fields, ID or active observation could not be verified.
    pub fn preview_profile_withdrawal(&mut self, input: &[u8]) -> Result<Value, String> {
        self.reviewed_withdrawal = None;
        let text = std::str::from_utf8(input).map_err(|error| error.to_string())?;
        let args = parse(text).map_err(|error| error.to_string())?;
        let proposal = self
            .running
            .preview_profile_withdrawal(&args)
            .map_err(|failure| said(&failure))?;
        let (review, display) = WithdrawalReview::from_preview(proposal)
            .ok_or("The withdrawal preview is incomplete.")?;
        self.reviewed_withdrawal = Some(review);
        Ok(display)
    }

    /// Saves the canonical withdrawal from the current browser review.
    /// # Errors
    /// The review is missing or stale, or the project refuses to save the withdrawal.
    pub fn save_reviewed_profile_withdrawal(&mut self, token: &str) -> Result<String, String> {
        let revocation = self
            .reviewed_withdrawal
            .as_ref()
            .and_then(|review| review.revocation_for(token))
            .ok_or("Preview the withdrawal again before saving it.")?;
        let stage = Value::Object(BTreeMap::from([
            ("do".to_owned(), text("stage_profile_withdrawal")),
            ("revocation".to_owned(), revocation.clone()),
        ]));
        let receipt = self
            .running
            .save_profile_withdrawal(&stage)
            .map_err(|failure| said(&failure))?;
        self.recorded.extend([stage, step_named("save")]);
        self.reviewed_withdrawal = None;
        receipt
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_text)
            .map(str::to_owned)
            .ok_or_else(|| "The withdrawal save returned no path.".to_owned())
    }

    /// Saves the canonical observation from the current browser review.
    /// # Errors
    /// The review is missing or stale, or the project refuses to save the observation.
    pub fn save_reviewed_profile_observation(&mut self, token: &str) -> Result<String, String> {
        let observation = self
            .reviewed_observation
            .as_ref()
            .and_then(|review| review.observation_for(token))
            .ok_or("Preview the observation again before saving it.")?;
        let stage = Value::Object(BTreeMap::from([
            ("do".to_owned(), text("stage_profile_observation")),
            ("observation".to_owned(), observation.clone()),
        ]));
        let receipt = self
            .running
            .save_profile_observation(&stage)
            .map_err(|failure| said(&failure))?;
        self.recorded.extend([stage, step_named("save")]);
        self.reviewed_observation = None;
        receipt
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_text)
            .map(str::to_owned)
            .ok_or_else(|| "The observation save returned no path.".to_owned())
    }

    /// Previews evidence citations and retains the exact reviewed edition for explicit save.
    /// # Errors
    /// The profile pin, field, citations or next edition refused.
    pub fn preview_profile_citations(&mut self, input: &[u8]) -> Result<Value, String> {
        self.preview_profile_change(input, Running::preview_profile_citations)
    }

    /// Previews a typed parameter change and retains its exact edition for an explicit save.
    ///
    /// # Errors
    /// The profile pin, proposed parameter or next edition refused.
    pub fn preview_profile_parameter(&mut self, input: &[u8]) -> Result<Value, String> {
        self.preview_profile_change(input, Running::preview_profile_parameter)
    }

    /// Previews accepted targets and retains the exact edition for an explicit save.
    ///
    /// # Errors
    /// The profile pin, proposed targets, rule scope or next edition refused.
    pub fn preview_profile_targets(&mut self, input: &[u8]) -> Result<Value, String> {
        self.preview_profile_change(input, Running::preview_profile_targets)
    }

    /// Previews retained rules and keeps the exact edition for an explicit save.
    /// # Errors
    /// The profile pin, rule list or next edition refused.
    pub fn preview_profile_rules(&mut self, input: &[u8]) -> Result<Value, String> {
        self.preview_profile_change(input, Running::preview_profile_rules)
    }

    fn preview_profile_change(
        &mut self,
        input: &[u8],
        preview: impl FnOnce(&Running<Shared>, &Value) -> Result<Value, Failure>,
    ) -> Result<Value, String> {
        self.reviewed_parameter = None;
        let invalid = || "The Factory Profile change could not be read.".to_owned();
        let text = std::str::from_utf8(input).map_err(|_| invalid())?;
        let args = parse_parameter_editor_input(text).map_err(|_| invalid())?;
        let proposal = preview(&self.running, &args).map_err(|failure| said(&failure))?;
        let (review, display) = ParameterReview::from_preview(proposal).ok_or_else(invalid)?;
        self.reviewed_parameter = Some(review);
        Ok(display)
    }

    /// Saves the canonical edition from the current profile review.
    ///
    /// # Errors
    /// The review is missing or stale, or the project refuses to save the edition.
    pub fn save_reviewed_profile_parameter(&mut self, token: &str) -> Result<String, String> {
        let Some(profile) = self
            .reviewed_parameter
            .as_ref()
            .and_then(|review| review.profile_for(token))
        else {
            return Err("Preview the edition change again before saving it.".to_owned());
        };
        let path = self.save_factory_profile(profile.clone())?;
        self.reviewed_parameter = None;
        Ok(path)
    }

    /// Regenerates the current size set and returns its revision, size digests and seam findings.
    ///
    /// # Errors
    /// The grading command refused a size or its result could not be read.
    pub fn regenerate_sizes(&mut self) -> Result<Value, String> {
        let record = self
            .issue(&step_named("regenerate"))
            .map_err(|failure| said(&failure))?;
        regeneration_preview(&record)
            .ok_or_else(|| "The regeneration report is incomplete.".to_owned())
    }

    /// Grades the current size set using rules derived from its recipe and compares the paths.
    ///
    /// # Errors
    /// The grading command refused a size or its result could not be read.
    pub fn grade_sizes(&mut self) -> Result<Value, String> {
        let record = self
            .issue(&step_named("grade"))
            .map_err(|error| said(&error))?;
        grade_rule_preview(&record)
            .ok_or_else(|| "The rule grading report is incomplete.".to_owned())
    }

    /// Checks the smallest and largest sizes after the engine reads back the rule data.
    ///
    /// # Errors
    /// The grading command could not check the size set or return its report.
    pub fn check_extreme_sizes(&mut self) -> Result<Value, String> {
        let record = self
            .issue(&step_named("check_extremes"))
            .map_err(|error| said(&error))?;
        extreme_size_preview(&record)
            .ok_or_else(|| "The extreme-size report is incomplete.".to_owned())
    }

    fn from_opening(
        opening: BTreeMap<String, Value>,
        disk: Shared,
        draft_step: Option<Value>,
        size: (i64, i64),
    ) -> Result<Self, String> {
        let mut fields = opening.clone();
        fields.insert("steps".to_owned(), Value::List(Vec::new()));
        let running = Running::open(&Value::Object(fields), disk.clone())
            .map_err(|failure| said(&failure))?;
        Ok(Self {
            running,
            disk,
            opening,
            draft_step,
            authored_draft: None,
            recorded: Vec::new(),
            bindings: Value::List(Vec::new()),
            scene: PatternScene::default(),
            view: View::new((1, 1)).map_err(|error| error.to_string())?,
            rung: 17,
            size,
            selected: None,
            measurement_unit: DisplayUnit::MILLIMETRES,
            status: "opened".to_owned(),
            failed: false,
            exported: None,
            reviewed_parameter: None,
            reviewed_observation: None,
            reviewed_withdrawal: None,
        })
    }

    // The one way anything reaches the Design: a step, handed to the session, and recorded if it was taken.
    fn issue(&mut self, step: &Value) -> Result<Value, Failure> {
        let record = self.running.step(step)?;
        self.recorded.push(step.clone());
        Ok(record)
    }

    // The first draft names its pieces, and the session keeps them, so every later one is the same plain step a project can replay.
    fn redraw(&mut self) -> Result<(), Failure> {
        if let Some(first) = self.draft_step.take() {
            self.issue(&first)?;
        } else {
            self.issue(&step_named("draft"))?;
        }
        let record = self.issue(&step_named("evaluate"))?;
        self.bindings = record
            .as_object()
            .and_then(|fields| fields.get("result"))
            .cloned()
            .unwrap_or(Value::List(Vec::new()));
        if let Some(pattern) = self.running.pattern() {
            self.scene = PatternScene::from_pattern(pattern)
                .map_err(|error| Failure::usage(&error.to_string()))?;
            self.authored_draft = None;
        }
        self.selected = None;
        Ok(())
    }

    fn say(&mut self, message: String, failed: bool) {
        self.status = message;
        self.failed = failed;
    }

    // An edit, then the drawing it makes. A value the draft cannot draw is taken back through the bus, so the shell never holds a Design it cannot show.
    fn edit(&mut self, step: &Value, what: &str) {
        if let Err(failure) = self.issue(step) {
            self.say(format!("{what}: {}", said(&failure)), true);
            return;
        }
        match self.redraw() {
            Ok(()) => self.say(
                format!("{what}: revision {}", self.running.revision()),
                false,
            ),
            Err(failure) => {
                let reason = said(&failure);
                let back = self.issue(&step_named("undo")).and_then(|_| self.redraw());
                match back {
                    Ok(()) => self.say(format!("{what} was taken back: {reason}"), true),
                    Err(next) => self.say(format!("{what}: {reason}; then {}", said(&next)), true),
                }
            }
        }
    }

    fn exported_bytes(&self, path: &str) -> Option<Vec<u8>> {
        let path = FilePath::new(path).ok()?;
        self.disk.read(&path).ok().flatten()
    }

    fn export(&mut self, step: &Value) {
        let fields = step.as_object();
        let path = fields
            .and_then(|fields| fields.get("path"))
            .and_then(Value::as_text)
            .unwrap_or("")
            .to_owned();
        let format = fields
            .and_then(|fields| fields.get("format"))
            .and_then(Value::as_text);
        let replace = fields.and_then(|fields| fields.get("replace"));
        if (replace.is_some() || format.is_some_and(|format| format.starts_with("profile_")))
            && replace != Some(&Value::Bool(true))
        {
            if let Some(occupied) = self.running.occupied_pattern_export_path(&path, format) {
                self.say(
                    format!(
                        "{occupied} already exists. Select Replace the existing draft to continue."
                    ),
                    true,
                );
                return;
            }
        }
        let written = self
            .issue(step)
            .and_then(|_| self.issue(&step_named("save")));
        if let Err(failure) = written {
            self.say(format!("export: {}", said(&failure)), true);
            return;
        }
        let Some(bytes) = self.exported_bytes(&path) else {
            self.say(format!("export: {path} is not in the project"), true);
            return;
        };
        let mut file = export_file(&path, &bytes);
        if format != Some("canonical") {
            let record = format!("{path}.record.json");
            let Some(contents) = self.exported_bytes(&record) else {
                self.say(format!("export: {record} is not in the project"), true);
                return;
            };
            file.insert(
                "record".to_owned(),
                Value::Object(export_file(&record, &contents)),
            );
        }
        self.exported = Some(Exported::Draft(Value::Object(file)));
        self.say(format!("exported {path}, {} bytes", bytes.len()), false);
    }

    fn prepare_graded_export(&mut self, step: &Value) -> Result<Vec<Value>, String> {
        let record = self.issue(step).map_err(|failure| said(&failure))?;
        let files = record
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_object)
            .and_then(|result| result.get("files"))
            .and_then(Value::as_list)
            .filter(|files| !files.is_empty())
            .ok_or_else(|| "The graded export returned no files.".to_owned())?;
        self.issue(&step_named("save"))
            .map_err(|failure| said(&failure))?;
        files
            .iter()
            .map(|file| {
                let path = file
                    .as_text()
                    .ok_or_else(|| "The graded export returned an invalid file path.".to_owned())?;
                let bytes = self
                    .exported_bytes(path)
                    .ok_or_else(|| format!("{path} is not in the project."))?;
                Ok(Value::Object(export_file(path, &bytes)))
            })
            .collect()
    }

    fn rung_for(&self) -> usize {
        // The largest zoom at which the whole drawing fits, in exact arithmetic.
        let room = |side: i64| i128::from((side - 2 * FIT_MARGIN).max(1));
        let fits = |zoom: &(i64, i64), extent: i64, side: i64| {
            i128::from(extent) * i128::from(PIXELS_PER_MILLIMETRE) * i128::from(zoom.0)
                <= room(side) * i128::from(zoom.1) * i128::from(MICROMETRES_PER_MILLIMETRE)
        };
        LADDER
            .iter()
            .rposition(|zoom| {
                fits(zoom, self.scene.width, self.size.0)
                    && fits(zoom, self.scene.height, self.size.1)
            })
            .unwrap_or(0)
    }

    fn fit(&mut self) -> Result<(), sc_viewport::ViewError> {
        self.rung = self.rung_for();
        let zoom = LADDER.get(self.rung).copied().unwrap_or((1, 1));
        self.view = View::new(zoom)?.pan(-FIT_MARGIN, -FIT_MARGIN)?;
        Ok(())
    }

    fn zoom(&mut self, closer: bool, x: i64, y: i64) -> Result<(), sc_viewport::ViewError> {
        let rung = if closer {
            (self.rung + 1).min(LADDER.len() - 1)
        } else {
            self.rung.saturating_sub(1)
        };
        let zoom = LADDER.get(rung).copied().unwrap_or((1, 1));
        self.view = self.view.zoom_about(zoom, x, y)?;
        self.rung = rung;
        Ok(())
    }

    fn pick_at(&mut self, x: i64, y: i64) -> Result<(), ViewError> {
        let (point, reach) = self.view.point_with_reach(x, y, PICK_REACH)?;
        self.selected = pick(&self.scene.pieces, point, reach).map(Selection::Edge);
        self.say(
            if self.selected.is_some() {
                "picked an edge".to_owned()
            } else {
                "nothing there".to_owned()
            },
            false,
        );
        Ok(())
    }

    fn snap_at(&mut self, x: i64, y: i64) -> Result<(), ViewError> {
        let (point, reach) = self.view.point_with_reach(x, y, PICK_REACH)?;
        self.selected = snap_within(&self.scene.pieces, point, reach).map(Selection::Vertex);
        let message = if self.selected.is_some() {
            "snapped to a cut vertex"
        } else {
            "no cut vertex there"
        };
        self.say(message.to_owned(), false);
        Ok(())
    }

    /// Does what the page asks: an edit through the bus, or a change of view. Returns the whole state to draw.
    pub fn act(&mut self, action: &str) -> Value {
        self.exported = None;
        match parse(action) {
            Ok(action) => self.dispatch(&action),
            Err(error) => self.say(format!("the action: {error}"), true),
        }
        self.state()
    }

    fn dispatch(&mut self, action: &Value) {
        let Some(fields) = action.as_object() else {
            return self.say("an action must be an object".to_owned(), true);
        };
        let what = fields.get("do").and_then(Value::as_text).unwrap_or("");
        let int = |name: &str| fields.get(name).and_then(Value::as_int).unwrap_or(0);
        let looked = match what {
            "change" => {
                let token = fields.get("token").and_then(Value::as_text).unwrap_or("?");
                return self.edit(action, &format!("{token} changed"));
            }
            "undo" => return self.edit(action, "undone"),
            "redo" => return self.edit(action, "redone"),
            "reopen" => {
                self.reviewed_parameter = None;
                return self.edit(action, "reopened");
            }
            "save" => {
                return match self.issue(action) {
                    Ok(_) => self.say(
                        format!("saved at revision {}", self.running.revision()),
                        false,
                    ),
                    Err(failure) => self.say(format!("save: {}", said(&failure)), true),
                };
            }
            "export_pattern" => return self.export(action),
            "export_graded" => {
                return match self.prepare_graded_export(action) {
                    Ok(files) => {
                        self.say(
                            format!("Prepared {} graded export files.", files.len()),
                            false,
                        );
                        self.exported = Some(Exported::Graded(files));
                    }
                    Err(reason) => self.say(format!("Graded export: {reason}"), true),
                };
            }
            "zoom" => self.zoom(
                !matches!(fields.get("closer"), Some(Value::Bool(false))),
                int("x"),
                int("y"),
            ),
            "pan" => self.view.pan(int("x"), int("y")).map(|view| {
                self.view = view;
            }),
            "pick" => self.pick_at(int("x"), int("y")),
            "snap" => self.snap_at(int("x"), int("y")),
            "select_piece" => {
                let piece = fields.get("piece").and_then(Value::as_text);
                let index = piece.and_then(|name| self.scene.piece_index(name));
                if let Some(index) = index {
                    self.selected = Some(Selection::Piece(index));
                    self.say(String::new(), false);
                } else {
                    self.say(
                        "The current drawing has no piece by that name.".to_owned(),
                        true,
                    );
                }
                return;
            }
            "set_measurement_unit" => {
                let requested = fields.get("unit").and_then(Value::as_text);
                if let Some(unit) = requested.and_then(DisplayUnit::from_symbol) {
                    self.measurement_unit = unit;
                } else {
                    self.say(
                        "Choose mm, cm or in for measurement units.".to_owned(),
                        true,
                    );
                }
                return;
            }
            "fit" => self.fit(),
            "resize" => {
                self.size = (int("width").max(1), int("height").max(1));
                self.fit()
            }
            other => return self.say(format!("no action is named {other}"), true),
        };
        if let Err(error) = looked {
            self.say(error.to_string(), true);
        }
    }

    fn pixels(&self, points: &[Point]) -> Value {
        let mut out = Vec::with_capacity(points.len() * 2);
        for point in points {
            if let Ok((x, y)) = self.view.pixel_of(*point) {
                out.push(fixed(x));
                out.push(fixed(y));
            }
        }
        Value::List(out)
    }

    fn selection(&self) -> Option<Value> {
        let selection = self.selected?;
        let name = self.scene.names.get(selection.piece_index())?;
        let mut fields = BTreeMap::from([("piece".to_owned(), text(name))]);
        match selection {
            Selection::Piece(index) => {
                fields.insert("kind".to_owned(), text("piece"));
                fields.insert(
                    "points".to_owned(),
                    self.pixels(self.scene.cut_outline(index)?),
                );
            }
            Selection::Edge(at) => {
                let [from, to] = self.scene.cut_edge(at)?;
                fields.insert("edge".to_owned(), number(at.edge));
                if let Ok(length) = from.distance_um(to) {
                    fields.insert("length_um".to_owned(), Value::Int(length));
                    if let Some(millimetres) =
                        DisplayUnit::MILLIMETRES.format(length.unsigned_abs())
                    {
                        fields.insert("length_mm".to_owned(), Value::Text(millimetres));
                    }
                    if let Some(display) = self.measurement_unit.format(length.unsigned_abs()) {
                        fields.insert(
                            "length_display".to_owned(),
                            Value::Text(format!("{display} {}", self.measurement_unit.symbol())),
                        );
                    }
                }
                fields.insert("points".to_owned(), self.pixels(&[from, to]));
            }
            Selection::Vertex(at) => {
                let point = self.scene.cut_vertex(at)?;
                fields.insert("kind".to_owned(), text("vertex"));
                fields.insert("vertex".to_owned(), number(at.edge));
                fields.insert("points".to_owned(), self.pixels(&[point]));
            }
        }
        Some(Value::Object(fields))
    }

    /// The state a page draws: revision, inputs, derived values, status, and every line in pixels.
    #[must_use]
    pub fn state(&self) -> Value {
        Value::Object(self.view_state())
    }

    /// State sent when a project opens, including its current draft's piece list.
    #[must_use]
    pub fn opening_state(&self) -> Value {
        let mut fields = self.view_state();
        let pattern = if self.authored_draft.is_some() {
            None
        } else {
            self.running.pattern()
        };
        let current = pattern.and_then(|_| self.running.inspect_draft_pieces().ok());
        let mut copies = self
            .authored_draft
            .as_ref()
            .or(current.as_ref())
            .and_then(cut_copies_by_piece)
            .unwrap_or_default();
        if let Some(Value::Object(mut authored)) = self.authored_draft.clone() {
            if let Some(Value::List(rows)) = authored.get_mut("pieces") {
                for row in rows {
                    let Value::Object(piece) = row else { continue };
                    if let Some(piece_copies) = piece
                        .get("name")
                        .and_then(Value::as_text)
                        .and_then(|name| copies.remove(name))
                    {
                        piece.insert("cut_copies".to_owned(), Value::List(piece_copies));
                    }
                }
            }
            fields.insert("authored_draft".to_owned(), Value::Object(authored));
        }
        let cut_plan = pattern.map_or(Ok(None), |_| self.running.draft_cut_plan());
        let cut_pieces = cut_plan
            .as_ref()
            .ok()
            .and_then(|plan| plan.as_ref()?.as_object()?.get("pieces")?.as_object());
        let materials = pattern.map_or(Ok(None), |_| self.running.draft_materials());
        let material_scope = materials.as_ref().ok().and_then(Option::as_ref);
        let layers = pattern
            .map(|_| self.running.draft_layer_indices())
            .transpose();
        let layer_indices = layers.as_ref().ok().and_then(Option::as_ref);
        let piece_list = pattern
            .into_iter()
            .flat_map(|pattern| pattern.pieces_in_name_order())
            .map(|piece| {
                let mut row = BTreeMap::from([
                    ("name".to_owned(), text(&piece.name)),
                    ("size".to_owned(), text(&piece.size)),
                    ("quantity".to_owned(), Value::Int(i64::from(piece.quantity))),
                    (
                        "layer_index".to_owned(),
                        layer_indices
                            .and_then(|indices| indices.get(&piece.name))
                            .map_or(Value::Null, |&index| Value::Int(i64::from(index))),
                    ),
                    (
                        "labels".to_owned(),
                        Value::List(piece.labels.iter().map(|label| text(&label.text)).collect()),
                    ),
                    (
                        "cut_instructions".to_owned(),
                        cut_pieces
                            .and_then(|pieces| pieces.get(&piece.name))
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                    (
                        "material_assignment".to_owned(),
                        material_scope
                            .and_then(|scope| piece_material_preview(scope, &piece.name))
                            .unwrap_or(Value::Null),
                    ),
                ]);
                if let Some(piece_copies) = copies.remove(&piece.name) {
                    row.insert("cut_copies".to_owned(), Value::List(piece_copies));
                }
                Value::Object(row)
            })
            .collect();
        fields.insert("piece_list".to_owned(), Value::List(piece_list));
        if let Err(error) = cut_plan {
            fields.insert("cut_plan_diagnostic".to_owned(), error.to_value());
        }
        if let Err(error) = materials {
            fields.insert("materials_diagnostic".to_owned(), error.to_value());
        }
        if let Err(error) = layers {
            fields.insert("failed".to_owned(), Value::Bool(true));
            fields.insert("status".to_owned(), text(&said(&error)));
        }
        match pattern.map_or(Ok(None), |_| self.running.draft_size_set()) {
            Ok(Some(sizes)) => {
                fields.insert("size_set".to_owned(), sizes);
            }
            Err(error) => {
                fields.insert("size_set_diagnostic".to_owned(), error.to_value());
            }
            Ok(None) => {}
        }
        Value::Object(fields)
    }

    fn view_state(&self) -> BTreeMap<String, Value> {
        let mut fields = BTreeMap::new();
        fields.insert("revision".to_owned(), Value::Text(self.running.revision()));
        fields.insert("can_undo".to_owned(), Value::Bool(self.running.can_undo()));
        fields.insert("can_redo".to_owned(), Value::Bool(self.running.can_redo()));
        fields.insert("status".to_owned(), text(&self.status));
        fields.insert("failed".to_owned(), Value::Bool(self.failed));
        fields.insert("steps".to_owned(), number(self.recorded.len()));
        fields.insert("pixel_units".to_owned(), Value::Int(PIXEL_UNITS));
        fields.insert(
            "measurement_unit".to_owned(),
            text(self.measurement_unit.symbol()),
        );
        fields.insert("piece_count".to_owned(), number(self.scene.pieces.len()));
        let inputs = self
            .running
            .inputs()
            .into_iter()
            .map(|(token, um)| {
                let mut input = BTreeMap::new();
                input.insert("token".to_owned(), Value::Text(token));
                input.insert("um".to_owned(), Value::Int(um));
                Value::Object(input)
            })
            .collect();
        fields.insert("inputs".to_owned(), Value::List(inputs));
        fields.insert("bindings".to_owned(), self.bindings.clone());
        let lines = self
            .scene
            .lines
            .iter()
            .map(|line| {
                let mut drawn = BTreeMap::new();
                drawn.insert("kind".to_owned(), text(line.kind.token()));
                drawn.insert("points".to_owned(), self.pixels(&line.points));
                Value::Object(drawn)
            })
            .collect();
        fields.insert("lines".to_owned(), Value::List(lines));
        let labels = self
            .scene
            .labels
            .iter()
            .map(|(at, label)| {
                let mut drawn = BTreeMap::new();
                drawn.insert("at".to_owned(), self.pixels(&[*at]));
                drawn.insert("text".to_owned(), text(label));
                Value::Object(drawn)
            })
            .collect();
        fields.insert("labels".to_owned(), Value::List(labels));
        fields.insert(
            "selected".to_owned(),
            self.selection().unwrap_or(Value::Null),
        );
        if let Some(exported) = &self.exported {
            let (field, value) = match exported {
                Exported::Draft(file) => ("file", file.clone()),
                Exported::Graded(files) => ("files", Value::List(files.clone())),
            };
            fields.insert(field.to_owned(), value);
        }
        fields
    }

    /// Everything done to the Design so far, as a session the command-line program can replay.
    #[must_use]
    pub fn recording(&self) -> Value {
        let mut fields = self.opening.clone();
        fields.insert("steps".to_owned(), Value::List(self.recorded.clone()));
        Value::Object(fields)
    }
}

#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn fixed(pixel: f64) -> Value {
    Value::Int((pixel * PIXEL_UNITS as f64).round() as i64)
}

#[cfg(test)]
mod tests {
    use sc_viewport::{Point, ViewError};

    #[test]
    fn cut_length_rounds_correctly_just_below_a_half_micrometre() {
        let from = Point { x: 0, y: 0 };
        let to = Point {
            x: 100_000_000,
            y: 10_000,
        };
        assert_eq!(from.distance_um(to), Ok(100_000_000));
        assert_eq!(from.distance_um(Point { y: 10_001, ..to }), Ok(100_000_001));
        assert_eq!(
            from.distance_um(Point {
                x: i64::MIN,
                y: i64::MIN
            }),
            Err(ViewError::TooLarge)
        );
    }
}
