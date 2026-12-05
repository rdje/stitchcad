//! Native chrome over the shared StitchCAD API.

use sc_api::{Api, ApiError};
use sc_cli::{profile_setup, Caller};
use sc_store::{file_type_without_links, FilePath, Value};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, State};

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod canvas;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod production_check;

struct Workspace(PathBuf);

#[derive(Debug, Serialize)]
struct ProjectError {
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<String>,
}

impl ProjectError {
    fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            field: None,
        }
    }
}

impl From<ApiError> for ProjectError {
    fn from(error: ApiError) -> Self {
        Self {
            code: error.code,
            message: error.message,
            field: error.field,
        }
    }
}

#[derive(Debug, Serialize)]
struct ProjectSummary {
    path: String,
    revision: String,
    session: Option<String>,
    drawing: Option<DrawingStatus>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum DrawingStatus {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Ready {
        piece_count: usize,
        view: String,
        #[serde(flatten)]
        details: DraftDetails,
    },
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Unavailable {
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        authored: Option<AuthoredDraft>,
    },
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Deserialize, Serialize)]
struct AuthoredDraft {
    size: String,
    pieces: Vec<AuthoredPiece>,
    #[serde(skip_serializing)]
    published_model: Option<PublishedDraftModel>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Deserialize, Serialize)]
struct AuthoredPiece {
    #[serde(skip_serializing)]
    id: Option<String>,
    name: String,
    quantity: u32,
    mirror_of: Option<String>,
    #[serde(skip_deserializing, skip_serializing_if = "Vec::is_empty")]
    cut_copies: Vec<DraftCutCopy>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Deserialize)]
struct PublishedDraftModel {
    state: String,
    copies: Vec<DraftCutCopy>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Deserialize, Serialize)]
struct DraftCutCopy {
    id: String,
    #[serde(skip_serializing)]
    piece_id: String,
    name: String,
    orientation: DraftCopyOrientation,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum DraftCopyOrientation {
    Authored,
    Reflected,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Serialize)]
struct DraftDetails {
    piece_list: Vec<DraftPiece>,
    cut_plan_notice: Option<String>,
    material_notice: Option<String>,
    size_set: Option<DraftSizeSet>,
    size_set_notice: Option<String>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Serialize)]
struct DraftSizeSet {
    sample: String,
    sizes: Vec<String>,
}

#[cfg(all(
    test,
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod tests {
    use super::{
        describe_profile_setup, preview_profile_setup, DraftDetails, DraftSizeSet, DrawingStatus,
    };
    use serde_json::json;

    #[test]
    fn profile_preview_bridge_returns_the_typed_edition_and_field_diagnostics() {
        let payload = describe_profile_setup().expect("localized setup");
        let setup = sc_store::parse(&payload).expect("setup values");
        let setup = setup.as_object().expect("setup fields");
        assert_eq!(setup["questions"].as_list().expect("questions").len(), 4);
        assert_eq!(
            setup["identity"].as_list().expect("identity fields").len(),
            5
        );
        let answers = r#"{"profile_id":"cutting-room","content_version":"1.0.0","vendor":"Example","product":"CAD","receiver_version":"13.x","answers":{"units":"mm","dxf_version_target":"r12","cut_sew_swap":false,"seam_allowance_policy":null}}"#;
        let output = preview_profile_setup(answers.to_owned()).expect("preview output");
        let preview = sc_store::parse(&output).expect("preview value");
        let profile = preview.as_object().expect("preview fields")["profile"]
            .as_object()
            .expect("typed edition");
        let parameters = profile["parameters"].as_list().expect("parameters");
        assert_eq!(
            parameters[2].as_object().expect("cut line")["value"],
            sc_store::Value::Bool(false)
        );
        let allowance = parameters[3].as_object().expect("allowance");
        assert_eq!(
            allowance["artifact_effect"].as_text(),
            Some("blocks_release")
        );
        assert!(!allowance.contains_key("value"));

        let output = preview_profile_setup(answers.replace(
            r#""profile_id":"cutting-room""#,
            r#""profile_id":"Cutting Room""#,
        ))
        .expect("field diagnostic output");
        let preview = sc_store::parse(&output).expect("preview value");
        let diagnostic = preview.as_object().expect("preview fields")["diagnostic"]
            .as_object()
            .expect("field diagnostic");
        assert_eq!(diagnostic["field"].as_text(), Some("profile_id"));
    }

    #[test]
    fn ready_drawing_serializes_grading_beside_piece_details() {
        let drawing = DrawingStatus::Ready {
            piece_count: 0,
            view: "3".to_owned(),
            details: DraftDetails {
                piece_list: Vec::new(),
                cut_plan_notice: None,
                material_notice: None,
                size_set: Some(DraftSizeSet {
                    sample: "M".to_owned(),
                    sizes: vec!["S".to_owned(), "M".to_owned(), "L".to_owned()],
                }),
                size_set_notice: None,
            },
        };
        assert_eq!(
            serde_json::to_value(drawing).ok(),
            Some(json!({
                "status": "ready", "piece_count": 0, "view": "3", "piece_list": [],
                "cut_plan_notice": null, "material_notice": null, "size_set_notice": null,
                "size_set": {"sample": "M", "sizes": ["S", "M", "L"]},
            }))
        );
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Debug, Serialize)]
struct DraftPiece {
    name: String,
    size: String,
    quantity: u32,
    layer_index: Option<i32>,
    labels: Vec<String>,
    cut_instructions: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cut_copies: Vec<DraftCutCopy>,
    material_assignment: Option<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Navigation {
    ZoomIn,
    ZoomOut,
    Fit,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum PointerNavigation {
    Pan {
        x: i64,
        y: i64,
    },
    Zoom {
        closer: bool,
        x: i64,
        y: i64,
    },
    Select {
        x: i64,
        y: i64,
        reach: u32,
        snap: bool,
    },
    #[cfg(target_os = "macos")]
    Measure,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[derive(Debug, Serialize)]
struct EdgeMeasurement {
    piece: String,
    length: Option<String>,
}

fn project_directory(root: &Path, path: &str) -> Result<PathBuf, ProjectError> {
    let path = FilePath::new(path)
        .map_err(|error| ProjectError::new("invalid_project_path", error.to_string()))?;
    let mut directory = root.to_path_buf();
    #[cfg(unix)]
    let root_device = {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(root)
            .map_err(|error| ProjectError::new("workspace", error.to_string()))?
            .dev()
    };
    for component in path.as_str().split('/') {
        if component.eq_ignore_ascii_case(".git") {
            return Err(ProjectError::new(
                "invalid_project_path",
                "Choose a project directory outside Git metadata.",
            ));
        }
        directory.push(component);
        let metadata = fs::symlink_metadata(&directory).map_err(|error| {
            ProjectError::new("project_directory", format!("Cannot open {path}: {error}"))
        })?;
        if !file_type_without_links(&metadata).is_some_and(|kind| kind.is_dir()) {
            return Err(ProjectError::new(
                "project_directory",
                format!("{path} must name real directories."),
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if metadata.dev() != root_device {
                return Err(ProjectError::new(
                    "project_volume",
                    "Choose a project on the workspace volume.",
                ));
            }
        }
        match fs::symlink_metadata(directory.join(".git")) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Ok(_) => {
                return Err(ProjectError::new(
                    "project_repository",
                    "Choose a project inside the StitchCAD repository.",
                ))
            }
            Err(error) => return Err(ProjectError::new("project_directory", error.to_string())),
        }
    }
    Ok(directory)
}

fn open_saved_project(root: &Path, path: &str) -> Result<(ProjectSummary, Api), ProjectError> {
    let directory = project_directory(root, path)?;
    let mut api = Api::new(Caller::local_human(), &directory, None)?;
    let args = Value::Object(BTreeMap::new());
    api.call("open_project", &args)?;
    let info = api.call("server_info", &args)?;
    let revision = info
        .as_object()
        .and_then(|fields| fields.get("revision"))
        .and_then(Value::as_text)
        .ok_or_else(|| {
            ProjectError::new(
                "project_revision",
                "The opened design did not report its revision.",
            )
        })?;
    Ok((
        ProjectSummary {
            path: path.to_owned(),
            revision: revision.to_owned(),
            session: None,
            drawing: None,
        },
        api,
    ))
}

#[tauri::command]
async fn inspect_project(
    path: String,
    workspace: State<'_, Workspace>,
    app: AppHandle,
) -> Result<ProjectSummary, ProjectError> {
    let root = workspace.inner().0.clone();
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::open(app, root, path).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = app;
        tauri::async_runtime::spawn_blocking(move || {
            open_saved_project(&root, &path).map(|(summary, _)| summary)
        })
        .await
        .map_err(|error| ProjectError::new("project_load", error.to_string()))?
    }
}

#[tauri::command]
fn describe_profile_setup() -> Result<String, ProjectError> {
    profile_setup::describe()
        .map(|setup| setup.to_text())
        .ok_or_else(|| {
            ProjectError::new(
                "profile_setup",
                "The Factory Profile questions could not be loaded.",
            )
        })
}

#[tauri::command]
fn preview_profile_setup(answers: String) -> Result<String, ProjectError> {
    let answers = sc_store::parse(&answers)
        .map_err(|error| ProjectError::new("profile_setup", error.to_string()))?;
    Ok(profile_setup::editor_preview(&answers).to_text())
}

#[tauri::command]
fn describe_profile_parameters() -> Result<String, ProjectError> {
    profile_setup::describe_parameters()
        .map(|catalog| catalog.to_text())
        .ok_or_else(|| {
            ProjectError::new(
                "profile_setup",
                "The Factory Profile fields could not be loaded.",
            )
        })
}

#[tauri::command]
async fn preview_profile_parameter(
    session: String,
    change: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::preview_profile_parameter(app, session, change).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, change, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Previewing Factory Profile changes is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn preview_profile_targets(
    session: String,
    change: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::preview_profile_targets(app, session, change).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, change, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Previewing Factory Profile changes is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn preview_profile_rules(
    session: String,
    change: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::preview_profile_rules(app, session, change).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, change, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Previewing Factory Profile changes is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn save_profile_parameter(
    session: String,
    review: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::save_reviewed_profile_parameter(app, session, review).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, review, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Saving Factory Profile changes is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn save_profile_edition(
    session: String,
    profile: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        let profile = sc_store::parse(&profile)
            .map_err(|error| ProjectError::new("profile_setup", error.to_string()))?;
        canvas::save_profile_edition(app, session, profile).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, profile, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Saving Factory Profile editions is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn list_profile_editions(session: String, app: AppHandle) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::list_profile_editions(app, session).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Viewing Factory Profile editions is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn read_profile_edition(
    session: String,
    profile_id: String,
    content_version: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::read_profile_edition(app, session, profile_id, content_version).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, profile_id, content_version, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Viewing Factory Profile editions is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn inspect_profile_uncertainty(
    session: String,
    profile_id: String,
    content_version: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::inspect_profile_uncertainty(app, session, profile_id, content_version).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, profile_id, content_version, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Viewing Factory Profile uncertainty is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn inspect_profile_format_policy(
    session: String,
    profile_id: String,
    content_version: String,
    target: String,
    stage: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::inspect_profile_format_policy(
            app,
            session,
            profile_id,
            content_version,
            target,
            stage,
        )
        .await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, profile_id, content_version, target, stage, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Checking Factory Profile format inputs is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn list_profile_evidence(
    session: String,
    profile_id: String,
    content_version: String,
    parameter: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::list_profile_evidence(app, session, profile_id, content_version, parameter).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, profile_id, content_version, parameter, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Viewing Factory Profile evidence is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn preview_profile_citations(
    session: String,
    change: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::preview_profile_citations(app, session, change).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, change, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Previewing Factory Profile changes is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn preview_profile_observation(
    session: String,
    draft: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::preview_profile_observation(app, session, draft).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, draft, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Previewing Factory Profile observations is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn preview_profile_withdrawal(
    session: String,
    draft: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::preview_profile_withdrawal(app, session, draft).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, draft, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Previewing Factory Profile withdrawals is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn save_profile_withdrawal(
    session: String,
    review: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::save_reviewed_profile_withdrawal(app, session, review).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, review, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Saving Factory Profile withdrawals is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn save_profile_observation(
    session: String,
    review: String,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::save_reviewed_profile_observation(app, session, review).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, review, app);
        Err(ProjectError::new(
            "profile_setup_unavailable",
            "Saving Factory Profile observations is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn regenerate_sizes(view: String, app: AppHandle) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::grading_report(app, view, canvas::GradingPath::Recipe).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (view, app);
        Err(ProjectError::new(
            "viewport",
            "The viewport is unavailable.",
        ))
    }
}

#[tauri::command]
async fn grade_by_rules(view: String, app: AppHandle) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::grading_report(app, view, canvas::GradingPath::Rules).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (view, app);
        Err(ProjectError::new(
            "viewport",
            "The viewport is unavailable.",
        ))
    }
}

#[tauri::command]
async fn check_extreme_sizes(view: String, app: AppHandle) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::grading_report(app, view, canvas::GradingPath::Extremes).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (view, app);
        Err(ProjectError::new(
            "viewport",
            "The viewport is unavailable.",
        ))
    }
}

#[tauri::command]
async fn export_graded(
    view: String,
    mode: String,
    app: AppHandle,
) -> Result<Vec<String>, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::export_graded(app, view, mode).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (view, mode, app);
        Err(ProjectError::new(
            "viewport",
            "The viewport is unavailable.",
        ))
    }
}

#[tauri::command]
async fn export_profile_draft(
    session: String,
    view: String,
    request: DraftExportRequest,
    app: AppHandle,
) -> Result<Vec<String>, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::export_profile_draft(app, session, view, request).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, view, request, app);
        Err(ProjectError::new(
            "viewport",
            "Draft export is unavailable on this target.",
        ))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DraftExportRequest {
    profile_id: String,
    content_version: String,
    notch_context: Option<String>,
    replace: bool,
    artifact: DraftExportArtifact,
}

#[derive(Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum ReleaseCandidateRequest {
    Single(DraftExportRequest),
    Combined { artifacts: Vec<DraftExportRequest> },
}

#[tauri::command]
async fn check_profile_production(
    session: String,
    view: String,
    request: DraftExportRequest,
    preview_manifest: Option<bool>,
    started: tauri::ipc::Channel<String>,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::check_profile_production(
            app,
            session,
            view,
            request,
            preview_manifest.unwrap_or(false),
            started,
        )
        .await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, view, request, preview_manifest, started, app);
        Err(ProjectError::new(
            "viewport",
            "The production check is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn cancel_profile_production(job: String, app: AppHandle) -> Result<(), ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        use tauri::Manager;
        app.state::<production_check::Checks>().cancel(&job)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (job, app);
        Err(ProjectError::new(
            "viewport",
            "The production check is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn preview_quote_pack(
    session: String,
    view: String,
    request: Option<String>,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::preview_quote_pack(app, session, view, request).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, view, request, app);
        Err(ProjectError::new(
            "viewport",
            "Quote pack preview is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn save_quote_pack(
    session: String,
    view: String,
    request: Option<String>,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::save_quote_pack(app, session, view, request).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, view, request, app);
        Err(ProjectError::new(
            "viewport",
            "Quote pack save is unavailable on this target.",
        ))
    }
}

#[tauri::command]
async fn prepare_release_candidate(
    session: String,
    view: String,
    request: ReleaseCandidateRequest,
    app: AppHandle,
) -> Result<String, ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::prepare_release_candidate(app, session, view, request).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (session, view, request, app);
        Err(ProjectError::new(
            "viewport",
            "Candidate preparation is unavailable on this target.",
        ))
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "format", rename_all = "snake_case", deny_unknown_fields)]
enum DraftExportArtifact {
    Dxf,
    Hpgl {
        #[serde(rename = "rollWidthUm")]
        roll_width_um: i64,
    },
    Pdf {
        layout: DraftPaperLayout,
    },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum DraftPaperLayout {
    A0,
    A0Tiled,
    A3Tiled,
    A4Tiled,
}

impl DraftPaperLayout {
    fn token(&self) -> &'static str {
        match self {
            Self::A0 => "a0",
            Self::A0Tiled => "a0_tiled",
            Self::A3Tiled => "a3_tiled",
            Self::A4Tiled => "a4_tiled",
        }
    }
}

#[tauri::command]
fn set_panel_open(open: bool, app: AppHandle) -> Result<(), ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::set_panel_open(&app, open)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (open, app);
        Ok(())
    }
}

#[tauri::command]
async fn navigate_viewport(action: Navigation, app: AppHandle) -> Result<(), ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::navigate(app, action).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (action, app);
        Err(ProjectError::new(
            "viewport",
            "The viewport is unavailable.",
        ))
    }
}

#[tauri::command]
async fn select_viewport_piece(
    view: String,
    piece: String,
    app: AppHandle,
) -> Result<(), ProjectError> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        canvas::select_piece(app, view, piece).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (view, piece, app);
        Err(ProjectError::new(
            "viewport",
            "The viewport is unavailable.",
        ))
    }
}

#[cfg(target_os = "macos")]
#[tauri::command]
async fn navigate_pointer(
    project: String,
    action: PointerNavigation,
    unit: String,
    app: AppHandle,
) -> Result<Option<EdgeMeasurement>, ProjectError> {
    canvas::navigate_pointer(app, project, action, &unit).await
}

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    if std::env::args_os().nth(1).as_deref()
        == Some(std::ffi::OsStr::new(production_check::WORKER_ARG))
    {
        return Ok(production_check::run_stdio()?);
    }

    let root = std::env::current_dir()?.canonicalize()?;
    if !root.join("apps/desktop/tauri.conf.json").is_file() {
        return Err(io::Error::other(
            "Launch StitchCAD from the repository root with scripts/run_desktop.py.",
        )
        .into());
    }
    let runtime = root.join("target/desktop/runtime");
    let builder = tauri::Builder::default().manage(Workspace(root));
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    let builder = builder.manage(production_check::Checks::default());
    #[cfg(target_os = "macos")]
    let builder = builder.invoke_handler(tauri::generate_handler![
        inspect_project,
        describe_profile_setup,
        preview_profile_setup,
        save_profile_edition,
        list_profile_editions,
        read_profile_edition,
        inspect_profile_uncertainty,
        inspect_profile_format_policy,
        list_profile_evidence,
        preview_profile_citations,
        preview_profile_observation,
        preview_profile_withdrawal,
        save_profile_withdrawal,
        save_profile_observation,
        describe_profile_parameters,
        preview_profile_parameter,
        preview_profile_targets,
        preview_profile_rules,
        save_profile_parameter,
        regenerate_sizes,
        grade_by_rules,
        check_extreme_sizes,
        export_graded,
        export_profile_draft,
        check_profile_production,
        cancel_profile_production,
        preview_quote_pack,
        save_quote_pack,
        prepare_release_candidate,
        set_panel_open,
        navigate_viewport,
        select_viewport_piece,
        navigate_pointer
    ]);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        inspect_project,
        describe_profile_setup,
        preview_profile_setup,
        save_profile_edition,
        list_profile_editions,
        read_profile_edition,
        inspect_profile_uncertainty,
        inspect_profile_format_policy,
        list_profile_evidence,
        preview_profile_citations,
        preview_profile_observation,
        preview_profile_withdrawal,
        save_profile_withdrawal,
        save_profile_observation,
        describe_profile_parameters,
        preview_profile_parameter,
        preview_profile_targets,
        preview_profile_rules,
        save_profile_parameter,
        regenerate_sizes,
        grade_by_rules,
        check_extreme_sizes,
        export_graded,
        export_profile_draft,
        check_profile_production,
        cancel_profile_production,
        preview_quote_pack,
        save_quote_pack,
        prepare_release_candidate,
        set_panel_open,
        navigate_viewport,
        select_viewport_piece
    ]);
    builder
        .setup(move |app| {
            #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
            canvas::attach(app, runtime)?;
            #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
            tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("StitchCAD")
            .inner_size(1000.0, 680.0)
            .min_inner_size(640.0, 460.0)
            .incognito(true)
            .data_directory(runtime)
            .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
