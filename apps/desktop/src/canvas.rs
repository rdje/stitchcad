//! Compose the project controls with the native viewport.

#[cfg(target_os = "linux")]
mod gtk_viewport;
mod renderer;

use super::{
    open_saved_project, DraftDetails, DraftPiece, DraftSizeSet, DrawingStatus, Navigation,
    ProjectError, ProjectSummary,
};
#[cfg(target_os = "macos")]
use super::{EdgeMeasurement, PointerNavigation};
use renderer::Renderer;
use sc_api::Api;
use sc_cli::{
    extreme_size_preview, grade_rule_preview, piece_material_preview, regeneration_preview,
};
use sc_store::Value;
#[cfg(target_os = "macos")]
use sc_viewport::DisplayUnit;
use sc_viewport::PatternScene;
use std::collections::BTreeMap;
use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use tauri::Webview;
use tauri::{async_runtime, App, AppHandle, LogicalPosition, LogicalSize, Manager, WindowEvent};
#[cfg(target_os = "macos")]
use tauri::{PhysicalPosition, Rect};
use tauri::{PhysicalSize, WebviewUrl};

const CHROME_HEIGHT: f64 = 196.0;

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[derive(serde::Serialize)]
struct ViewportLabel<'a> {
    at: (f64, f64),
    text: &'a str,
}

struct Canvas {
    renderer: Arc<Mutex<Option<Renderer>>>,
    graphics_error: Option<String>,
    opening: async_runtime::Mutex<()>,
    open_draft: Arc<Mutex<Option<OpenDraft>>>,
    #[cfg(target_os = "macos")]
    input: Option<Webview>,
}

struct OpenDraft {
    view: String,
    api: Api,
}

pub(super) enum GradingPath {
    Recipe,
    Rules,
    Extremes,
}

impl OpenDraft {
    fn check_view(&self, view: &str) -> Result<(), ProjectError> {
        if self.view != view {
            return Err(ProjectError::new(
                "drawing_changed",
                "This request belongs to an earlier drawing.",
            ));
        }
        Ok(())
    }

    fn grade(&mut self, view: &str, path: GradingPath) -> Result<Value, ProjectError> {
        self.check_view(view)?;
        let args = Value::Object(BTreeMap::new());
        let report = match path {
            GradingPath::Recipe => regeneration_preview(&self.api.call("regenerate_sizes", &args)?),
            GradingPath::Rules => grade_rule_preview(&self.api.call("grade_by_rules", &args)?),
            GradingPath::Extremes => extreme_size_preview(&self.api.call("check_extremes", &args)?),
        };
        report
            .ok_or_else(|| ProjectError::new("grading_report", "The grading report is incomplete."))
    }

    fn export_graded(&mut self, view: &str, mode: &str) -> Result<Vec<String>, ProjectError> {
        self.check_view(view)?;
        let args = Value::Object(BTreeMap::from([
            ("mode".to_owned(), Value::Text(mode.to_owned())),
            ("semantics".to_owned(), Value::Text("sew_as_1".to_owned())),
            (
                "path".to_owned(),
                Value::Text(format!("exports/graded-{mode}")),
            ),
        ]));
        self.api
            .save_graded_export(&args)?
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_object)
            .and_then(|result| result.get("files"))
            .and_then(Value::as_list)
            .filter(|files| !files.is_empty())
            .and_then(|files| {
                files
                    .iter()
                    .map(|file| file.as_text().map(str::to_owned))
                    .collect()
            })
            .ok_or_else(|| {
                ProjectError::new("grading_report", "The export file list is incomplete.")
            })
    }
}

#[cfg(test)]
mod grading_tests {
    use super::{open_saved_project, GradingPath, OpenDraft};
    use sc_store::{parse, DirectoryRepository, FilePath, MemoryRepository, Repository, Value};
    use std::{collections::BTreeMap, fs, path::PathBuf, time::SystemTime};

    #[test]
    fn grading_uses_only_the_open_drafting_session() {
        let current = std::env::current_dir().expect("working directory");
        let root = current
            .ancestors()
            .find(|path| path.join("apps/desktop/tauri.conf.json").is_file())
            .expect("repository root");
        let scratch = root.join("target/tmp");
        fs::create_dir_all(&scratch).expect("test storage");
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let relative = format!(
            "target/tmp/native-regeneration-{}-{nonce}",
            std::process::id()
        );
        let path = root.join(&relative);
        fs::create_dir(&path).expect("unique project directory");
        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let fixture = Fixture(path);
        let repository = DirectoryRepository::new(&fixture.0).expect("project files");
        let session = parse(include_str!(
            "../../../conformance/reference-skirt/session.json"
        ))
        .expect("reference session");
        let mut fields = session.as_object().expect("session fields").clone();
        let original = fields["steps"].as_list().expect("reference steps");
        let draft_and_save = vec![original[1].clone(), original.last().expect("save").clone()];
        fields.insert("steps".to_owned(), Value::List(draft_and_save));
        let reference = Value::Object(fields);
        sc_cli::replay(&reference, repository).expect("save the reference draft");

        let (summary, mut api) = open_saved_project(root, &relative).expect("open the saved draft");
        api.call("draft_pattern", &Value::Object(BTreeMap::new()))
            .expect("draw the sample");
        let mut draft = OpenDraft {
            view: "1".to_owned(),
            api,
        };
        assert_eq!(
            draft
                .grade("0", GradingPath::Rules)
                .expect_err("older view")
                .code,
            "drawing_changed"
        );
        assert_eq!(
            draft
                .export_graded("0", "base_plus_rules")
                .expect_err("older export view")
                .code,
            "drawing_changed"
        );
        assert!(!fixture.0.join("exports").exists());
        let mut files = Vec::new();
        for (mode, count) in [
            ("base_plus_rules", 4),
            ("embedded_rules", 4),
            ("all_contours", 2),
        ] {
            let saved = draft
                .export_graded("1", mode)
                .expect("save the graded files");
            assert_eq!(saved.len(), count);
            assert_eq!(saved[0], format!("exports/graded-{mode}.dxf"));
            files.extend(saved);
        }
        let mut replayed = MemoryRepository::new();
        sc_cli::replay(&reference, &mut replayed).expect("seed the replay");
        sc_cli::replay(
            &draft.api.recording().expect("recorded exports"),
            &mut replayed,
        )
        .expect("replay the native exports");
        for file in files {
            let expected = replayed
                .read(&FilePath::new(&file).expect("file path"))
                .expect("read replayed project")
                .expect("replayed file");
            assert_eq!(
                fs::read(fixture.0.join(&file)).expect("saved export"),
                expected
            );
        }
        let saved_draft = fixture.0.join("draft.json");
        let original = fs::read(&saved_draft).expect("saved draft bytes");
        fs::write(&saved_draft, "{}").expect("simulate a later disk edit");
        let refused = parse(
            r#"{"mode":"all_contours","semantics":"sew_as_1","path":"exports/graded-refused"}"#,
        )
        .expect("graded export arguments");
        let before = draft.api.recording();
        let error = draft
            .api
            .save_graded_export(&refused)
            .expect_err("a stale drawing must not replace the saved project");
        assert_eq!(error.code, "stale_project");
        assert_eq!(draft.api.recording(), before);
        let report = draft
            .grade("1", GradingPath::Recipe)
            .expect("regenerate the open draft");
        let report = report.as_object().expect("report fields");
        assert_eq!(
            report["revision"].as_text(),
            Some(summary.revision.as_str())
        );
        let sizes: Vec<_> = report["sizes"]
            .as_list()
            .expect("regenerated sizes")
            .iter()
            .map(|size| {
                size.as_object().expect("size fields")["size"]
                    .as_text()
                    .expect("size name")
            })
            .collect();
        assert_eq!(sizes, ["XS", "S", "M", "L", "XL"]);
        let report = draft
            .grade("1", GradingPath::Rules)
            .expect("grade the open draft");
        let report = report.as_object().expect("report fields");
        let comparison = report["equivalence"].as_object().expect("comparison");
        let findings = comparison["findings"].as_list().expect("seam findings");
        assert_eq!(findings.len(), 16);
        assert_eq!(
            findings[0].as_object().expect("first finding")["difference_um"].as_text(),
            Some("-779")
        );
        let report = draft
            .grade("1", GradingPath::Extremes)
            .expect("check the open draft's end sizes");
        let report = report.as_object().expect("report fields");
        assert_eq!(
            report["through"].as_text(),
            Some("a .rul file, read back by this project's own engine")
        );
        let checks = report["checks"].as_list().expect("end-size checks");
        assert_eq!(checks.len(), 18);
        let failed: Vec<_> = checks
            .iter()
            .map(|check| check.as_object().expect("check fields"))
            .filter(|check| check["verdict"].as_text() == Some("fails"))
            .map(|check| check["size"].as_text())
            .collect();
        assert_eq!(failed, [Some("XS"), Some("XL")]);
        assert_eq!(fs::read_to_string(&saved_draft).expect("read disk"), "{}");
        fs::write(&saved_draft, original).expect("restore the fixture");
        draft
            .api
            .call("save_project", &Value::Object(BTreeMap::new()))
            .expect("save after the conflict is gone");
        assert!(!fixture.0.join("exports/graded-refused.dxf").exists());
        assert!(!fixture
            .0
            .join("exports/graded-refused.dxf.record.json")
            .exists());
    }
}

#[cfg(target_os = "macos")]
fn input_bounds(size: PhysicalSize<u32>, chrome_height: u32) -> Rect {
    Rect {
        position: PhysicalPosition::new(0.0, f64::from(chrome_height)).into(),
        size: PhysicalSize::new(size.width, size.height.saturating_sub(chrome_height)).into(),
    }
}

fn chrome_size(size: PhysicalSize<u32>, scale: f64) -> PhysicalSize<u32> {
    let toolbar_size = LogicalSize::new(0.0, CHROME_HEIGHT).to_physical::<u32>(scale);
    PhysicalSize::new(size.width, toolbar_size.height.min(size.height))
}

fn chrome_webview_size(window: PhysicalSize<u32>, toolbar: PhysicalSize<u32>) -> PhysicalSize<u32> {
    if cfg!(target_os = "linux") {
        window
    } else {
        toolbar
    }
}

pub(super) fn attach(app: &mut App, runtime: PathBuf) -> Result<(), Box<dyn Error>> {
    let window = tauri::Window::builder(app, "main")
        .title("StitchCAD")
        .inner_size(1080.0, 740.0)
        .min_inner_size(640.0, 460.0)
        .build()?;
    let size = window.inner_size()?;
    let scale = window.scale_factor()?;
    let toolbar = chrome_size(size, scale);
    let height = toolbar.height;
    let controls =
        tauri::webview::WebviewBuilder::new("controls", WebviewUrl::App("index.html".into()))
            .data_directory(runtime.clone())
            .incognito(true);
    #[cfg(target_os = "linux")]
    let controls = controls.transparent(true).initialization_script(format!(
        "window.__STITCHCAD_GTK_CHROME_HEIGHT__ = {CHROME_HEIGHT};"
    ));
    let chrome = window.add_child(
        controls,
        LogicalPosition::new(0.0, 0.0),
        chrome_webview_size(size, toolbar),
    )?;
    #[cfg(target_os = "linux")]
    let overlay = gtk_viewport::overlay(&window)?;
    let renderer = Arc::new(Mutex::new(None));
    let (initial_renderer, graphics_error) = match Renderer::new(
        window.clone(),
        size,
        height,
        #[cfg(target_os = "linux")]
        &overlay,
        &chrome,
        #[cfg(target_os = "linux")]
        Arc::downgrade(&renderer),
    ) {
        Ok(renderer) => (Some(renderer), None),
        Err(error) => (None, Some(error.to_string())),
    };
    #[cfg(target_os = "macos")]
    let input = {
        let bounds = input_bounds(size, height);
        match window.add_child(
            tauri::webview::WebviewBuilder::new("viewport", WebviewUrl::App("index.html".into()))
                .data_directory(runtime)
                .incognito(true)
                .focused(false)
                .transparent(true)
                .initialization_script("window.__STITCHCAD_VIEWPORT__ = true;"),
            bounds.position,
            bounds.size,
        ) {
            Ok(input) => Some(input),
            Err(error) => {
                eprintln!("StitchCAD viewport input: {error}");
                None
            }
        }
    };
    *renderer
        .lock()
        .map_err(|error| std::io::Error::other(error.to_string()))? = initial_renderer;
    #[cfg(target_os = "linux")]
    gtk_viewport::attach_input(&overlay, Arc::clone(&renderer));
    app.manage(Canvas {
        renderer: Arc::clone(&renderer),
        graphics_error,
        opening: async_runtime::Mutex::new(()),
        open_draft: Arc::new(Mutex::new(None)),
        #[cfg(target_os = "macos")]
        input: input.clone(),
    });
    let resize_window = window.clone();
    let resize_renderer = Arc::clone(&renderer);
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Focused(true)) {
            if let (Ok(size), Ok(scale)) =
                (resize_window.inner_size(), resize_window.scale_factor())
            {
                redraw(
                    &resize_renderer,
                    size,
                    chrome_size(size, scale).height,
                    #[cfg(target_os = "macos")]
                    input.as_ref(),
                );
            }
            return;
        }
        let (size, scale) = match event {
            WindowEvent::Resized(size) => match resize_window.scale_factor() {
                Ok(scale) => (*size, scale),
                Err(error) => {
                    eprintln!("StitchCAD viewport scale: {error}");
                    return;
                }
            },
            WindowEvent::ScaleFactorChanged {
                scale_factor,
                new_inner_size,
                ..
            } => (*new_inner_size, *scale_factor),
            WindowEvent::Destroyed => {
                if let Ok(mut renderer) = resize_renderer.lock() {
                    *renderer = None;
                }
                return;
            }
            _ => return,
        };
        let controls = chrome_size(size, scale);
        if let Err(error) = chrome.set_size(chrome_webview_size(size, controls)) {
            eprintln!("StitchCAD controls resize: {error}");
        }
        #[cfg(target_os = "macos")]
        if let Some(input) = &input {
            if let Err(error) = input.set_bounds(input_bounds(size, controls.height)) {
                eprintln!("StitchCAD viewport input resize: {error}");
            }
        }
        redraw(
            &resize_renderer,
            size,
            controls.height,
            #[cfg(target_os = "macos")]
            input.as_ref(),
        );
    });
    if let Err(error) = window.set_focus() {
        eprintln!("StitchCAD viewport focus: {error}");
    }
    redraw(
        &renderer,
        size,
        height,
        #[cfg(target_os = "macos")]
        None,
    );
    Ok(())
}

fn redraw(
    renderer: &Mutex<Option<Renderer>>,
    size: PhysicalSize<u32>,
    chrome_height: u32,
    #[cfg(target_os = "macos")] input: Option<&Webview>,
) {
    if let Ok(mut renderer) = renderer.lock() {
        if let Some(renderer) = renderer.as_mut() {
            if let Err(error) = renderer.resize(size, chrome_height) {
                eprintln!("StitchCAD viewport: {error}");
                return;
            }
            #[cfg(target_os = "macos")]
            publish_labels(input, renderer);
        }
    }
}

#[cfg(target_os = "macos")]
fn publish_labels(input: Option<&Webview>, renderer: &Renderer) {
    if let Some(input) = input {
        publish_annotations(input, &renderer.viewport_labels());
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn publish_annotations(input: &Webview, labels: &[ViewportLabel<'_>]) {
    let result = serde_json::to_string(labels).map_err(|error| error.to_string()).and_then(|labels| {
        input.eval(format!("window.__STITCHCAD_VIEWPORT_LABELS__ = {labels}; window.__STITCHCAD_LABELS_CHANGED__?.();"))
            .map_err(|error| error.to_string())
    });
    if let Err(error) = result {
        eprintln!("StitchCAD draft labels: {error}");
    }
}

pub(super) async fn open(
    app: AppHandle,
    root: PathBuf,
    path: String,
) -> Result<ProjectSummary, ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    let graphics_error = canvas.graphics_error.clone();
    let (mut summary, drawing) = async_runtime::spawn_blocking(move || {
        let (mut summary, mut api) = open_saved_project(&root, &path)?;
        if let Some(message) = graphics_error {
            summary.drawing = Some(DrawingStatus::Unavailable { message });
            return Ok((summary, None));
        }
        let args = Value::Object(BTreeMap::new());
        let drawing = api
            .call("draft_pattern", &args)
            .and_then(|_| api.call("describe_pattern", &args))
            .map_err(|error| error.message)
            .and_then(|described| {
                let details = described
                    .as_object()
                    .ok_or("The draft description is unavailable.")?;
                let mut cut_pieces: BTreeMap<String, serde_json::Value> = details
                    .get("cut_plan")
                    .and_then(Value::as_object)
                    .and_then(|plan| plan.get("pieces"))
                    .map(|pieces| serde_json::from_str(&pieces.to_text()))
                    .transpose()
                    .map_err(|error| error.to_string())?
                    .unwrap_or_default();
                let notice = |name| {
                    details
                        .get(name)
                        .and_then(Value::as_object)
                        .and_then(|diagnostic| diagnostic.get("message"))
                        .and_then(Value::as_text)
                        .map(str::to_owned)
                };
                let cut_plan_notice = notice("cut_plan_diagnostic");
                let material_notice = notice("materials_diagnostic");
                let size_set_notice = notice("size_set_diagnostic");
                let size_set = details
                    .get("size_set")
                    .and_then(Value::as_object)
                    .and_then(|set| {
                        let sample = set.get("sample")?.as_text()?.to_owned();
                        let sizes = set
                            .get("declared_sizes")?
                            .as_list()?
                            .iter()
                            .map(|size| Some(size.as_object()?.get("name")?.as_text()?.to_owned()))
                            .collect::<Option<Vec<_>>>()?;
                        Some(DraftSizeSet { sample, sizes })
                    });
                let materials = details.get("materials");
                let layers: BTreeMap<_, _> = details
                    .get("pieces")
                    .and_then(Value::as_list)
                    .into_iter()
                    .flatten()
                    .filter_map(|piece| {
                        let fields = piece.as_object()?;
                        let name = fields.get("name")?.as_text()?;
                        let index = fields.get("layer_index")?.as_int()?;
                        Some((name, i32::try_from(index).ok()?))
                    })
                    .collect();
                let pattern = api.drawn_pattern().map_err(|error| error.message)?;
                let scene =
                    PatternScene::from_pattern(pattern).map_err(|error| error.to_string())?;
                let mut piece_list = Vec::with_capacity(pattern.pieces.len());
                for piece in pattern.pieces_in_name_order() {
                    let material_assignment = materials
                        .and_then(|scope| piece_material_preview(scope, &piece.name))
                        .map(|record| serde_json::from_str(&record.to_text()))
                        .transpose()
                        .map_err(|error| error.to_string())?;
                    piece_list.push(DraftPiece {
                        name: piece.name.clone(),
                        size: piece.size.clone(),
                        quantity: piece.quantity,
                        layer_index: layers.get(piece.name.as_str()).copied(),
                        labels: piece
                            .labels
                            .iter()
                            .map(|label| label.text.clone())
                            .collect(),
                        cut_instructions: cut_pieces.remove(&piece.name),
                        material_assignment,
                    });
                }
                Ok((
                    scene,
                    DraftDetails {
                        piece_list,
                        cut_plan_notice,
                        material_notice,
                        size_set,
                        size_set_notice,
                    },
                    api,
                ))
            });
        Ok::<_, ProjectError>((summary, Some(drawing)))
    })
    .await
    .map_err(|error| ProjectError::new("project_load", error.to_string()))??;

    let Some(drawing) = drawing else {
        return Ok(summary);
    };
    let (scene, details, api) = match drawing {
        Ok((scene, details, api)) => (Some(scene), Ok(details), Some(api)),
        Err(message) => (None, Err(message), None),
    };
    let piece_count = scene.as_ref().map_or(0, |scene| scene.pieces.len());
    let number = apply_view(&app, &canvas, move |renderer| renderer.show(scene)).await?;
    let view = number.to_string();
    *canvas
        .open_draft
        .lock()
        .map_err(|error| ProjectError::new("project_load", error.to_string()))? =
        api.map(|api| OpenDraft {
            view: view.clone(),
            api,
        });
    #[cfg(target_os = "macos")]
    if let Some(input) = &canvas.input {
        let project = if piece_count > 0 {
            format!("\"{view}\"")
        } else {
            "null".to_owned()
        };
        if let Err(error) = input.eval(format!(
            "window.__STITCHCAD_VIEWPORT_PROJECT__ = {project}; window.__STITCHCAD_VIEWPORT_CHANGED__?.();"
        )) {
            eprintln!("StitchCAD viewport input: {error}");
        }
    }
    summary.drawing = Some(match details {
        Ok(details) => DrawingStatus::Ready {
            piece_count,
            view,
            details,
        },
        Err(message) => DrawingStatus::Unavailable { message },
    });
    Ok(summary)
}

pub(super) async fn grading_report(
    app: AppHandle,
    view: String,
    path: GradingPath,
) -> Result<String, ProjectError> {
    with_open_draft(app, move |draft| {
        draft.grade(&view, path).map(|report| report.to_text())
    })
    .await
}

pub(super) async fn export_graded(
    app: AppHandle,
    view: String,
    mode: String,
) -> Result<Vec<String>, ProjectError> {
    with_open_draft(app, move |draft| draft.export_graded(&view, &mode)).await
}

async fn with_open_draft<T: Send + 'static>(
    app: AppHandle,
    operation: impl FnOnce(&mut OpenDraft) -> Result<T, ProjectError> + Send + 'static,
) -> Result<T, ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    let open_draft = Arc::clone(&canvas.open_draft);
    async_runtime::spawn_blocking(move || {
        let mut opened = open_draft
            .lock()
            .map_err(|error| ProjectError::new("grading", error.to_string()))?;
        let draft = opened.as_mut().ok_or_else(|| {
            ProjectError::new(
                "drawing_unavailable",
                "Open a drafted project before grading.",
            )
        })?;
        operation(draft)
    })
    .await
    .map_err(|error| ProjectError::new("grading", error.to_string()))?
}

pub(super) async fn navigate(app: AppHandle, action: Navigation) -> Result<(), ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    apply_view(&app, &canvas, move |renderer| renderer.navigate(action)).await
}

pub(super) async fn select_piece(
    app: AppHandle,
    view: String,
    piece: String,
) -> Result<(), ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    apply_view(&app, &canvas, move |renderer| {
        if !renderer.shows_view(&view) {
            return Err(io::Error::other("The selected row belongs to an earlier drawing.").into());
        }
        renderer.select_piece(&piece)
    })
    .await?;
    #[cfg(target_os = "macos")]
    if let Some(input) = &canvas.input {
        if let Err(error) = input.eval("window.__STITCHCAD_VIEWPORT_MEASUREMENT_CHANGED__?.();") {
            eprintln!("StitchCAD viewport measurement: {error}");
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub(super) async fn navigate_pointer(
    app: AppHandle,
    project: String,
    action: PointerNavigation,
    unit: &str,
) -> Result<Option<EdgeMeasurement>, ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    let unit = DisplayUnit::from_symbol(unit).ok_or_else(|| {
        ProjectError::new(
            "measurement_unit",
            "Choose mm, cm or in for measurement units.",
        )
    })?;
    apply_view(&app, &canvas, move |renderer| {
        if !renderer.shows_view(&project) {
            return Ok(None);
        }
        let show_measurement = matches!(
            &action,
            PointerNavigation::Select { .. } | PointerNavigation::Measure
        );
        renderer.navigate_pointer(action)?;
        Ok(if show_measurement {
            renderer.edge_measurement(unit)
        } else {
            None
        })
    })
    .await
}

async fn apply_view<T: Send + 'static>(
    app: &AppHandle,
    canvas: &Canvas,
    action: impl FnOnce(&mut Renderer) -> Result<T, Box<dyn Error>> + Send + 'static,
) -> Result<T, ProjectError> {
    let renderer = Arc::clone(&canvas.renderer);
    #[cfg(target_os = "macos")]
    let input = canvas.input.clone();
    let (send, mut receive) = async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let result = renderer
            .lock()
            .map_err(|error| error.to_string())
            .and_then(|mut renderer| {
                let renderer = renderer
                    .as_mut()
                    .ok_or_else(|| "The viewport is closed.".to_owned())?;
                let result = action(renderer).map_err(|error| error.to_string());
                #[cfg(target_os = "macos")]
                if result.is_ok() {
                    publish_labels(input.as_ref(), renderer);
                }
                result
            });
        let _ = send.try_send(result);
    })
    .map_err(|error| ProjectError::new("viewport", error.to_string()))?;
    receive
        .recv()
        .await
        .ok_or_else(|| {
            ProjectError::new(
                "viewport",
                "The viewport closed before it could draw the frame.",
            )
        })?
        .map_err(|error| ProjectError::new("viewport", error))
}
