//! The `wasm-viewer` runtime profile's entry point: runs a session against a project image.
//!
//! The browser holds the project as one image, which it stores in IndexedDB in a single transaction. Everything
//! between the two is ordinary Rust, shared with the native program, so both give the same bytes.
use sc_store::{parse, FilePath, MemoryRepository, Project, ProjectStore, Value};
use std::collections::BTreeMap;

pub mod shell;

#[doc = include_str!("../../../docs/book/src/spec/dev-shell.md")]
mod dev_shell_examples {}

/// The project image as canonical text: each file's path and its bytes in hexadecimal.
#[must_use]
pub fn image_to_text(repository: &MemoryRepository) -> String {
    let mut fields = BTreeMap::new();
    for (path, bytes) in repository.image() {
        fields.insert(path.to_string(), Value::Text(to_hex(bytes)));
    }
    Value::Object(fields).to_text()
}

/// Builds an image of a project in an independent memory store.
///
/// # Errors
/// The project cannot be represented in the current store format.
pub fn project_to_image(project: &Project) -> Result<String, String> {
    let (mut store, _) =
        ProjectStore::open(MemoryRepository::new()).map_err(|error| error.to_string())?;
    store.save(project).map_err(|error| error.to_string())?;
    Ok(image_to_text(&store.into_repository()))
}

/// A project image from its canonical text. An empty text is an empty project.
///
/// # Errors
/// The text is not an image: not canonical text, a bad path, or bad hexadecimal.
pub fn image_from_text(text: &str) -> Result<MemoryRepository, String> {
    if text.trim().is_empty() {
        return Ok(MemoryRepository::new());
    }
    let value = parse(text).map_err(|error| format!("the project image: {error}"))?;
    let fields = value
        .as_object()
        .ok_or("the project image must be an object")?;
    let mut files = BTreeMap::new();
    for (path, bytes) in fields {
        let path = FilePath::new(path).map_err(|error| error.to_string())?;
        let hex = bytes
            .as_text()
            .ok_or_else(|| format!("{path} must be hexadecimal text"))?;
        files.insert(
            path.clone(),
            from_hex(hex).ok_or_else(|| format!("{path} is not hexadecimal"))?,
        );
    }
    Ok(MemoryRepository::from_image(files))
}

fn to_hex(bytes: &[u8]) -> String {
    let digit = |value: u8| char::from_digit(u32::from(value), 16).unwrap_or('0');
    bytes
        .iter()
        .flat_map(|byte| [digit(byte >> 4), digit(byte & 15)])
        .collect()
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u32> = text
        .chars()
        .map(|character| character.to_digit(16))
        .collect::<Option<_>>()?;
    digits
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => u8::try_from(high * 16 + low).ok(),
            _ => None,
        })
        .collect()
}

/// What a run returns: the transcript and the project image after it, or a structured failure.
#[must_use]
pub fn run(session: &str, image: &str) -> Value {
    match run_inner(session, image) {
        Ok(value) => value,
        Err(failure) => failure,
    }
}

fn plain_failure(message: String) -> Value {
    let mut fields = BTreeMap::new();
    fields.insert("failed".to_owned(), Value::Text("usage".to_owned()));
    fields.insert("message".to_owned(), Value::Text(message));
    Value::Object(fields)
}

fn run_inner(session: &str, image: &str) -> Result<Value, Value> {
    let session = parse(session).map_err(|error| plain_failure(format!("the session: {error}")))?;
    let mut repository = image_from_text(image).map_err(plain_failure)?;
    let transcript =
        sc_cli::replay(&session, &mut repository).map_err(|failure| failure.to_value())?;
    let mut fields = BTreeMap::new();
    fields.insert("transcript".to_owned(), transcript);
    fields.insert("image".to_owned(), Value::Text(image_to_text(&repository)));
    Ok(Value::Object(fields))
}

/// The WebAssembly exports. Bytes cross one at a time, so nothing here needs a raw pointer.
#[allow(unsafe_code, missing_docs)]
pub mod exports {
    use super::shell::Shell;
    use sc_cli::profile_setup;
    use sc_store::{parse, Value};
    use std::cell::RefCell;

    thread_local! {
        static SESSION: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static IMAGE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    fn with_slot<T>(slot: u32, action: impl FnOnce(&mut Vec<u8>) -> T) -> T {
        let cell = if slot == 0 { &SESSION } else { &IMAGE };
        cell.with(|bytes| action(&mut bytes.borrow_mut()))
    }

    /// Empties an input: 0 is the session, and anything else is the image.
    #[no_mangle]
    pub extern "C" fn sc_input_clear(slot: u32) {
        with_slot(slot, Vec::clear);
    }

    /// Appends one byte to an input.
    #[no_mangle]
    pub extern "C" fn sc_input_push(slot: u32, byte: u32) {
        with_slot(slot, |bytes| bytes.push(u8::try_from(byte).unwrap_or(0)));
    }

    /// Runs the session, leaving the result as the output.
    #[no_mangle]
    pub extern "C" fn sc_run() {
        let read = |slot| with_slot(slot, |bytes| String::from_utf8_lossy(bytes).into_owned());
        let result = super::run(&read(0), &read(1)).to_text();
        OUTPUT.with(|bytes| *bytes.borrow_mut() = result.into_bytes());
    }

    /// The output's length in bytes.
    #[no_mangle]
    pub extern "C" fn sc_output_len() -> u32 {
        OUTPUT.with(|bytes| u32::try_from(bytes.borrow().len()).unwrap_or(u32::MAX))
    }

    /// One byte of the output.
    #[no_mangle]
    pub extern "C" fn sc_output_byte(at: u32) -> u32 {
        OUTPUT.with(|bytes| {
            let at = usize::try_from(at).unwrap_or(usize::MAX);
            bytes.borrow().get(at).copied().map_or(0, u32::from)
        })
    }

    thread_local! {
        static SHELL: RefCell<Option<super::shell::Shell>> = const { RefCell::new(None) };
    }

    fn set_output(text: String) {
        OUTPUT.with(|bytes| *bytes.borrow_mut() = text.into_bytes());
    }

    /// Opens the session in input 0 in the dev shell, drawn for a canvas this size, leaving its state as the output.
    /// Returns 0, or 1 with the reason as the output.
    #[no_mangle]
    pub extern "C" fn sc_shell_open(width: i64, height: i64) -> u32 {
        let session = with_slot(0, |bytes| String::from_utf8_lossy(bytes).into_owned());
        set_shell(super::shell::Shell::open(&session, (width, height)))
    }

    /// Opens the saved project image in input 1 and outputs the viewport state and piece list.
    /// Returns 0 on open or 1 with a diagnostic. A refused image preserves the current shell.
    #[no_mangle]
    pub extern "C" fn sc_shell_open_project(width: i64, height: i64) -> u32 {
        let opened = with_slot(1, |bytes| {
            std::str::from_utf8(bytes)
                .map_err(|error| format!("The project image is not UTF-8: {error}"))
                .and_then(|image| super::shell::Shell::open_project(image, (width, height)))
        });
        set_shell(opened)
    }

    fn set_shell(opened: Result<super::shell::Shell, String>) -> u32 {
        match opened {
            Ok(shell) => {
                set_output(shell.opening_state().to_text());
                SHELL.with(|cell| *cell.borrow_mut() = Some(shell));
                0
            }
            Err(reason) => {
                set_output(reason);
                1
            }
        }
    }

    /// Saves the open project and leaves its canonical image as the output.
    /// Returns 0 on save or 1 with a diagnostic.
    #[no_mangle]
    pub extern "C" fn sc_shell_save_project() -> u32 {
        let saved = SHELL.with(|cell| match cell.borrow_mut().as_mut() {
            Some(shell) => shell.save_project_image(),
            None => Err("Open a project before saving.".to_owned()),
        });
        match saved {
            Ok(image) => {
                set_output(image);
                0
            }
            Err(reason) => {
                set_output(reason);
                1
            }
        }
    }

    /// Outputs an independent copy of the current project image without saving it.
    /// Returns 0 with the image or 1 with a diagnostic.
    #[no_mangle]
    pub extern "C" fn sc_shell_snapshot_project() -> u32 {
        let snapshot = SHELL.with(|cell| match cell.borrow().as_ref() {
            Some(shell) => shell.project_snapshot_image(),
            None => Err("Open a project before taking its snapshot.".to_owned()),
        });
        match snapshot {
            Ok(image) => {
                set_output(image);
                0
            }
            Err(reason) => {
                set_output(reason);
                1
            }
        }
    }

    /// Regenerates the open project's size set. Returns 0 with the preview or 1 with a diagnostic.
    #[no_mangle]
    pub extern "C" fn sc_shell_regenerate_sizes() -> u32 {
        size_report(super::shell::Shell::regenerate_sizes)
    }

    /// Grades the open project's size set. Returns 0 with the preview or 1 with a diagnostic.
    #[no_mangle]
    pub extern "C" fn sc_shell_grade_sizes() -> u32 {
        size_report(super::shell::Shell::grade_sizes)
    }

    /// Checks the smallest and largest sizes. Returns 0 with the report or 1 with a diagnostic.
    #[no_mangle]
    pub extern "C" fn sc_shell_check_extreme_sizes() -> u32 {
        size_report(super::shell::Shell::check_extreme_sizes)
    }

    /// Returns the guided Factory Profile fields and choices.
    #[no_mangle]
    pub extern "C" fn sc_profile_setup_describe() -> u32 {
        let Some(setup) = profile_setup::describe() else {
            set_output("The Factory Profile questions could not be loaded.".to_owned());
            return 1;
        };
        set_output(setup.to_text());
        0
    }

    /// Reports a private edition or a field-linked diagnostic for the answers in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_setup_preview() -> u32 {
        let args = with_slot(1, |bytes| {
            std::str::from_utf8(bytes)
                .ok()
                .and_then(|text| parse(text).ok())
        });
        let Some(args) = args else {
            set_output("The Factory Profile form could not be read.".to_owned());
            return 1;
        };
        set_output(profile_setup::editor_preview(&args).to_text());
        0
    }

    /// Saves the reviewed Factory Profile in input 1 and reports its path in the project image.
    #[no_mangle]
    pub extern "C" fn sc_profile_setup_save() -> u32 {
        let result = with_slot(1, |bytes| {
            let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
            let profile = parse(text).map_err(|error| error.to_string())?;
            SHELL.with(|cell| {
                cell.borrow_mut()
                    .as_mut()
                    .ok_or_else(|| "Open a project before saving a Factory Profile.".to_owned())?
                    .save_factory_profile(profile)
            })
        });
        match result {
            Ok(path) => {
                set_output(path);
                0
            }
            Err(reason) => {
                set_output(reason);
                1
            }
        }
    }

    fn profile_edition_report(run: impl FnOnce(&mut Shell) -> Result<Value, String>) -> u32 {
        let result = SHELL.with(|cell| {
            let mut shell = cell.borrow_mut();
            run(shell
                .as_mut()
                .ok_or("Open a project before viewing its Factory Profile editions.")?)
        });
        match result {
            Ok(report) => {
                set_output(report.to_text());
                0
            }
            Err(reason) => {
                set_output(reason);
                1
            }
        }
    }

    /// Lists private Factory Profile editions and per-file diagnostics in the open project.
    #[no_mangle]
    pub extern "C" fn sc_profile_editions_list() -> u32 {
        profile_edition_report(|shell| shell.list_profile_editions())
    }

    /// Reads the private Factory Profile edition selected by the exact pin in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_edition_read() -> u32 {
        profile_pin_report(Shell::read_profile_edition)
    }

    /// Reads uncertainty and evidence for the exact Factory Profile pin in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_uncertainty_inspect() -> u32 {
        profile_pin_report(Shell::inspect_profile_uncertainty)
    }

    /// Reads required format policy for the exact Factory Profile pin, target and stage in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_format_policy_inspect() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let invalid = || "Choose a saved profile edition, target and stage.".to_owned();
                let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
                let request = parse(text).map_err(|_| invalid())?;
                let fields = request
                    .as_object()
                    .filter(|fields| fields.len() == 4)
                    .ok_or_else(invalid)?;
                let field = |name| {
                    fields
                        .get(name)
                        .and_then(Value::as_text)
                        .ok_or_else(invalid)
                };
                shell.inspect_profile_format_policy(
                    field("profile_id")?,
                    field("content_version")?,
                    field("target")?,
                    field("stage")?,
                )
            })
        })
    }

    /// Checks production inputs for the saved edition, target and writer settings in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_production_check() -> u32 {
        production_request(Shell::check_profile_production)
    }

    /// Previews the release manifest for the saved edition, target and writer settings in input 1.
    #[no_mangle]
    pub extern "C" fn sc_production_manifest_preview() -> u32 {
        production_request(Shell::preview_production_manifest)
    }

    /// Previews the per-garment quote pack for the open draft.
    #[no_mangle]
    pub extern "C" fn sc_quote_pack_preview() -> u32 {
        profile_edition_report(Shell::preview_quote_pack)
    }

    /// Previews the quote using the request JSON in input 1.
    #[no_mangle]
    pub extern "C" fn sc_quote_pack_preview_request() -> u32 {
        production_request(Shell::preview_quote_pack_request)
    }

    /// Saves the checked quote pack and returns both verified files.
    #[no_mangle]
    pub extern "C" fn sc_quote_pack_save() -> u32 {
        profile_edition_report(Shell::save_quote_pack)
    }

    /// Saves and verifies the quote using the request JSON in input 1.
    #[no_mangle]
    pub extern "C" fn sc_quote_pack_save_request() -> u32 {
        production_request(Shell::save_quote_pack_request)
    }

    /// Prepares and saves an unapproved candidate for the writer settings in input 1.
    #[no_mangle]
    pub extern "C" fn sc_prepare_release_candidate() -> u32 {
        production_request(Shell::prepare_release_candidate)
    }

    /// Reads the verified files for the SHA-256 candidate identity in input 1.
    #[no_mangle]
    pub extern "C" fn sc_release_candidate_files() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let digest = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
                shell.release_candidate_files(digest)
            })
        })
    }

    fn production_request(run: impl FnOnce(&mut Shell, Value) -> Result<Value, String>) -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
                let request = parse(text).map_err(|error| error.to_string())?;
                run(shell, request)
            })
        })
    }

    fn profile_pin_report(read: impl FnOnce(&Shell, &str, &str) -> Result<Value, String>) -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let invalid = || "Choose a profile name and exact content version.".to_owned();
                let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
                let pin = parse(text).map_err(|_| invalid())?;
                let fields = pin
                    .as_object()
                    .filter(|fields| fields.len() == 2)
                    .ok_or_else(invalid)?;
                let field = |name| {
                    fields
                        .get(name)
                        .and_then(Value::as_text)
                        .ok_or_else(invalid)
                };
                read(shell, field("profile_id")?, field("content_version")?)
            })
        })
    }

    /// Lists matching evidence for the private profile field selected in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_evidence_list() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let invalid = || "Choose a saved profile edition and field.".to_owned();
                let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
                let pin = parse(text).map_err(|_| invalid())?;
                let fields = pin
                    .as_object()
                    .filter(|fields| fields.len() == 3)
                    .ok_or_else(invalid)?;
                let field = |name| {
                    fields
                        .get(name)
                        .and_then(Value::as_text)
                        .ok_or_else(invalid)
                };
                shell.list_profile_evidence(
                    field("profile_id")?,
                    field("content_version")?,
                    field("parameter")?,
                )
            })
        })
    }

    /// Returns the registered profile parameter catalog for the editor.
    #[no_mangle]
    pub extern "C" fn sc_profile_parameters_describe() -> u32 {
        let Some(catalog) = profile_setup::describe_parameters() else {
            set_output("The Factory Profile fields could not be loaded.".to_owned());
            return 1;
        };
        set_output(catalog.to_text());
        0
    }

    /// Previews the private parameter change in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_parameter_preview() -> u32 {
        profile_edition_report(|shell| with_slot(1, |bytes| shell.preview_profile_parameter(bytes)))
    }

    /// Previews the private citation change in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_citations_preview() -> u32 {
        profile_edition_report(|shell| with_slot(1, |bytes| shell.preview_profile_citations(bytes)))
    }

    /// Previews the private evidence observation in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_observation_preview() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| shell.preview_profile_observation(bytes))
        })
    }

    /// Previews the private evidence withdrawal in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_withdrawal_preview() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| shell.preview_profile_withdrawal(bytes))
        })
    }

    /// Saves the canonical withdrawal selected by the review token in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_withdrawal_save() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let review = std::str::from_utf8(bytes)
                    .map_err(|_| "The withdrawal review could not be read.".to_owned())?;
                shell
                    .save_reviewed_profile_withdrawal(review)
                    .map(Value::Text)
            })
        })
    }

    /// Saves the canonical observation selected by the review token in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_observation_save() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let review = std::str::from_utf8(bytes)
                    .map_err(|_| "The observation review could not be read.".to_owned())?;
                shell
                    .save_reviewed_profile_observation(review)
                    .map(Value::Text)
            })
        })
    }

    /// Previews the private accepted target change in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_targets_preview() -> u32 {
        profile_edition_report(|shell| with_slot(1, |bytes| shell.preview_profile_targets(bytes)))
    }

    /// Previews the private rule change in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_rules_preview() -> u32 {
        profile_edition_report(|shell| with_slot(1, |bytes| shell.preview_profile_rules(bytes)))
    }

    /// Saves the canonical Factory Profile edition identified by the review token in input 1.
    #[no_mangle]
    pub extern "C" fn sc_profile_parameter_save() -> u32 {
        profile_edition_report(|shell| {
            with_slot(1, |bytes| {
                let review = std::str::from_utf8(bytes)
                    .map_err(|_| "The Factory Profile review could not be read.".to_owned())?;
                shell
                    .save_reviewed_profile_parameter(review)
                    .map(Value::Text)
            })
        })
    }

    fn size_report(run: fn(&mut super::shell::Shell) -> Result<sc_store::Value, String>) -> u32 {
        let result = SHELL.with(|cell| match cell.borrow_mut().as_mut() {
            Some(shell) => run(shell),
            None => Err("Open a drafted project before grading sizes.".to_owned()),
        });
        match result {
            Ok(report) => {
                set_output(report.to_text());
                0
            }
            Err(reason) => {
                set_output(reason);
                1
            }
        }
    }

    /// Does the action in input 1 in the open shell, leaving its state as the output. Returns 0, or 1 if no shell is open.
    #[no_mangle]
    pub extern "C" fn sc_shell_act() -> u32 {
        let action = with_slot(1, |bytes| String::from_utf8_lossy(bytes).into_owned());
        SHELL.with(|cell| match cell.borrow_mut().as_mut() {
            Some(shell) => {
                set_output(shell.act(&action).to_text());
                0
            }
            None => 1,
        })
    }

    /// Leaves everything done to the Design so far as the output, as a session. Returns 0, or 1 if no shell is open.
    #[no_mangle]
    pub extern "C" fn sc_shell_recording() -> u32 {
        SHELL.with(|cell| match cell.borrow().as_ref() {
            Some(shell) => {
                set_output(shell.recording().to_text());
                0
            }
            None => 1,
        })
    }

    // The canvas spike's exports: the corpus, its answers, and one exact view.
    thread_local! {
        static PIECES: RefCell<Vec<sc_viewport::Piece>> = const { RefCell::new(Vec::new()) };
        static VIEW: RefCell<Option<sc_viewport::View>> = const { RefCell::new(None) };
    }

    /// Generates the corpus for a seed, and leaves it as the output.
    #[no_mangle]
    pub extern "C" fn sc_spike_load(seed: u32) {
        let text = super::corpus_text(u64::from(seed));
        OUTPUT.with(|bytes| *bytes.borrow_mut() = text.into_bytes());
        PIECES.with(|pieces| *pieces.borrow_mut() = sc_viewport::corpus(u64::from(seed)).pieces);
    }

    fn found(edge: Option<sc_viewport::EdgeRef>) -> i64 {
        edge.map_or(-1, |edge| {
            i64::try_from(edge.piece * 100_000 + edge.edge).unwrap_or(-1)
        })
    }

    /// The edge within reach of a world point, as piece * 100000 + edge, or -1.
    #[no_mangle]
    pub extern "C" fn sc_spike_pick(x: i64, y: i64, reach: i64) -> i64 {
        PIECES.with(|pieces| {
            found(sc_viewport::pick(
                &pieces.borrow(),
                sc_viewport::Point { x, y },
                reach,
            ))
        })
    }

    /// The vertex nearest a world point, as piece * 100000 + vertex, or -1.
    #[no_mangle]
    pub extern "C" fn sc_spike_snap(x: i64, y: i64) -> i64 {
        PIECES.with(|pieces| {
            found(sc_viewport::snap(
                &pieces.borrow(),
                sc_viewport::Point { x, y },
            ))
        })
    }

    /// Starts a view at this zoom. Returns 0, or 1 if the zoom is refused.
    #[no_mangle]
    pub extern "C" fn sc_view_new(numerator: i64, denominator: i64) -> u32 {
        let view = sc_viewport::View::new((numerator, denominator));
        let failed = u32::from(view.is_err());
        VIEW.with(|cell| *cell.borrow_mut() = view.ok());
        failed
    }

    fn change(
        action: impl FnOnce(sc_viewport::View) -> Result<sc_viewport::View, sc_viewport::ViewError>,
    ) -> u32 {
        VIEW.with(|cell| {
            let current = *cell.borrow();
            match current.map(action) {
                Some(Ok(next)) => {
                    *cell.borrow_mut() = Some(next);
                    0
                }
                _ => 1,
            }
        })
    }

    /// Changes the zoom about a screen position. Returns 0, or 1 if it could not.
    #[no_mangle]
    pub extern "C" fn sc_view_zoom_about(numerator: i64, denominator: i64, x: i64, y: i64) -> u32 {
        change(|view| view.zoom_about((numerator, denominator), x, y))
    }

    /// Moves by whole pixels. Returns 0, or 1 if it could not.
    #[no_mangle]
    pub extern "C" fn sc_view_pan(x: i64, y: i64) -> u32 {
        change(|view| view.pan(x, y))
    }

    fn read<T: Default>(action: impl FnOnce(sc_viewport::View) -> T) -> T {
        VIEW.with(|cell| (*cell.borrow()).map(action).unwrap_or_default())
    }

    /// The renderer's scale: pixels per micrometre.
    #[no_mangle]
    pub extern "C" fn sc_view_scale() -> f64 {
        read(|view| view.transform().0)
    }

    /// The renderer's horizontal offset, in pixels.
    #[no_mangle]
    pub extern "C" fn sc_view_offset_x() -> f64 {
        read(|view| view.transform().1)
    }

    /// The renderer's vertical offset, in pixels.
    #[no_mangle]
    pub extern "C" fn sc_view_offset_y() -> f64 {
        read(|view| view.transform().2)
    }

    /// A world point's exact screen x.
    #[no_mangle]
    pub extern "C" fn sc_view_pixel_x(x: i64, y: i64) -> f64 {
        read(|view| {
            view.pixel_of(sc_viewport::Point { x, y })
                .map_or(0.0, |pixel| pixel.0)
        })
    }

    /// A world point's exact screen y.
    #[no_mangle]
    pub extern "C" fn sc_view_pixel_y(x: i64, y: i64) -> f64 {
        read(|view| {
            view.pixel_of(sc_viewport::Point { x, y })
                .map_or(0.0, |pixel| pixel.1)
        })
    }

    /// The world x nearest a screen position, to the micrometre.
    #[no_mangle]
    pub extern "C" fn sc_view_point_x(x: i64, y: i64) -> i64 {
        read(|view| view.point_of_pixel(x, y).map_or(0, |point| point.x))
    }

    /// The world y nearest a screen position, to the micrometre.
    #[no_mangle]
    pub extern "C" fn sc_view_point_y(x: i64, y: i64) -> i64 {
        read(|view| view.point_of_pixel(x, y).map_or(0, |point| point.y))
    }
}

/// The canvas spike's corpus as canonical text, in the form the spike's page reads.
#[must_use]
pub fn corpus_text(seed: u64) -> String {
    let set = sc_viewport::corpus(seed);
    let coordinates = |points: &[sc_viewport::Point]| {
        Value::List(
            points
                .iter()
                .flat_map(|point| [Value::Int(point.x), Value::Int(point.y)])
                .collect(),
        )
    };
    let probes = |probes: &[sc_viewport::Probe]| {
        Value::List(
            probes
                .iter()
                .map(|probe| {
                    Value::List(vec![
                        Value::Int(probe.at.x),
                        Value::Int(probe.at.y),
                        Value::Int(i64::try_from(probe.piece).unwrap_or(0)),
                        Value::Int(i64::try_from(probe.entity).unwrap_or(0)),
                    ])
                })
                .collect(),
        )
    };
    let pieces = set.pieces.iter().map(|piece| {
        let mut fields = BTreeMap::new();
        fields.insert("outline".to_owned(), coordinates(&piece.outline));
        fields.insert("annotations".to_owned(), coordinates(&piece.annotations));
        Value::Object(fields)
    });
    let mut fields = BTreeMap::new();
    fields.insert("pieces".to_owned(), Value::List(pieces.collect()));
    fields.insert("picks".to_owned(), probes(&set.picks));
    fields.insert("snaps".to_owned(), probes(&set.snaps));
    Value::Object(fields).to_text()
}
