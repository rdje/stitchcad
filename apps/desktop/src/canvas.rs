//! Compose the project controls with the native viewport.

#[cfg(target_os = "linux")]
mod gtk_viewport;
mod renderer;

use super::{
    open_saved_project, production_check, AuthoredDraft, DraftDetails, DraftExportArtifact,
    DraftExportRequest, DraftPiece, DraftSizeSet, DrawingStatus, Navigation, ProjectError,
    ProjectSummary, ReleaseCandidateRequest,
};
#[cfg(target_os = "macos")]
use super::{EdgeMeasurement, PointerNavigation};
use renderer::Renderer;
use sc_api::Api;
use sc_cli::profile_setup::{parse_parameter_editor_input, ParameterReview, WithdrawalReview};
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
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{
    async_runtime, App, AppHandle, LogicalPosition, LogicalSize, Manager, Webview, Window,
    WindowEvent,
};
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
    open_project: Arc<Mutex<Option<OpenProject>>>,
    layout: Arc<WindowLayout>,
}

struct OpenProject {
    session: u64,
    view: Option<String>,
    api: Api,
    reviewed_change: Option<ReviewedProfileEdit>,
}

enum ReviewedProfileEdit {
    Edition(ParameterReview),
    Observation(sc_cli::profile_setup::ObservationReview),
    Withdrawal(WithdrawalReview),
}

struct ProfileArtifactOptions {
    target: &'static str,
    format: &'static str,
    path: String,
    fields: BTreeMap<String, Value>,
}

pub(super) enum GradingPath {
    Recipe,
    Rules,
    Extremes,
}

impl OpenProject {
    fn check_view(&self, view: &str) -> Result<(), ProjectError> {
        match self.view.as_deref() {
            Some(current) if current == view => Ok(()),
            Some(_) => Err(ProjectError::new(
                "drawing_changed",
                "This request belongs to an earlier drawing.",
            )),
            None => Err(drawing_unavailable()),
        }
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

    fn check_project_session(&self, session: &str) -> Result<(), ProjectError> {
        if self.session.to_string() == session {
            Ok(())
        } else {
            Err(ProjectError::new(
                "project_changed",
                "This request belongs to an earlier open project.",
            ))
        }
    }

    fn quote_request(request: Option<&str>) -> Result<Value, ProjectError> {
        let Some(request) = request else {
            return Ok(Value::Null);
        };
        let settings = sc_store::parse(request)
            .map_err(|error| ProjectError::new("invalid_input", error.to_string()))?;
        if settings.as_object().is_none() {
            return Err(ProjectError::new(
                "invalid_input",
                "Quote settings must be an object.",
            ));
        }
        Ok(settings)
    }

    fn preview_quote_pack(
        &mut self,
        session: &str,
        view: &str,
        request: Option<&str>,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        self.check_view(view)?;
        let receipt = self
            .api
            .call("preview_quote_pack", &Self::quote_request(request)?)?;
        receipt
            .as_object()
            .and_then(|fields| fields.get("result"))
            .cloned()
            .map(sc_cli::profile_setup::edition_for_display)
            .ok_or_else(|| {
                ProjectError::new("quote_report", "The quote preview returned no report.")
            })
    }

    fn save_quote_pack(
        &mut self,
        session: &str,
        view: &str,
        request: Option<&str>,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        self.check_view(view)?;
        let receipt = self
            .api
            .save_quote_pack_request(&Self::quote_request(request)?)?;
        receipt
            .as_object()
            .and_then(|fields| fields.get("result"))
            .cloned()
            .ok_or_else(|| {
                ProjectError::new("quote_receipt", "The quote save returned no receipt.")
            })
    }

    fn export_profile_draft(
        &mut self,
        session: &str,
        view: &str,
        request: &DraftExportRequest,
    ) -> Result<Vec<String>, ProjectError> {
        self.check_project_session(session)?;
        self.check_view(view)?;
        let ProfileArtifactOptions {
            format,
            path,
            mut fields,
            ..
        } = self.profile_artifact_options(request, request.notch_context.as_deref())?;
        fields.insert("format".to_owned(), Value::Text(format.to_owned()));
        fields.insert("path".to_owned(), Value::Text(path.clone()));
        fields.insert("replace".to_owned(), Value::Bool(request.replace));
        self.api.save_pattern_export(&Value::Object(fields))?;
        let record = format!("{path}.record.json");
        Ok(vec![path, record])
    }

    fn production_check_input(
        &self,
        session: &str,
        view: &str,
        request: &DraftExportRequest,
        preview_manifest: bool,
    ) -> Result<String, ProjectError> {
        self.check_project_session(session)?;
        self.check_view(view)?;
        let request = self.production_artifact_request(request)?;
        let project = self.api.local_project_snapshot()?;
        let image = sc_viewer::project_to_image(&project)
            .map_err(|message| ProjectError::new("project_snapshot", message))?;
        Ok(Value::Object(BTreeMap::from([
            ("project".to_owned(), Value::Text(image)),
            ("request".to_owned(), request),
            ("preview_manifest".to_owned(), Value::Bool(preview_manifest)),
        ]))
        .to_text())
    }

    fn prepare_release_candidate(
        &mut self,
        session: &str,
        view: &str,
        request: &ReleaseCandidateRequest,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        self.check_view(view)?;
        let request = match request {
            ReleaseCandidateRequest::Single(request) => {
                self.production_artifact_request(request)?
            }
            ReleaseCandidateRequest::Combined { artifacts } => {
                let artifacts = artifacts
                    .iter()
                    .map(|request| self.production_artifact_request(request))
                    .collect::<Result<Vec<_>, _>>()?;
                Value::Object(BTreeMap::from([(
                    "artifacts".to_owned(),
                    Value::List(artifacts),
                )]))
            }
        };
        let receipt = self.api.save_release_candidate(&request)?;
        receipt
            .as_object()
            .and_then(|fields| fields.get("result"))
            .cloned()
            .ok_or_else(|| {
                ProjectError::new(
                    "release_receipt",
                    "Candidate preparation returned no receipt.",
                )
            })
    }

    fn production_artifact_request(
        &self,
        request: &DraftExportRequest,
    ) -> Result<Value, ProjectError> {
        let ProfileArtifactOptions {
            target, mut fields, ..
        } = self.profile_artifact_options(request, None)?;
        fields.insert("target".to_owned(), Value::Text(target.to_owned()));
        Ok(Value::Object(fields))
    }

    fn profile_artifact_options(
        &self,
        request: &DraftExportRequest,
        notch_context: Option<&str>,
    ) -> Result<ProfileArtifactOptions, ProjectError> {
        let profile_id = &request.profile_id;
        let version = &request.content_version;
        let edition = self
            .api
            .read_profile_edition_for_display(profile_id, version)?;
        let schema_version = edition
            .as_object()
            .and_then(|fields| fields.get("schema_version"))
            .and_then(Value::as_text)
            .ok_or_else(|| {
                ProjectError::new("profile_schema", "The edition has no schema version.")
            })?;
        let mut pin = BTreeMap::from([
            (
                "path".to_owned(),
                Value::Text(format!("profiles/{profile_id}/{version}.json")),
            ),
            ("profile_id".to_owned(), Value::Text(profile_id.to_owned())),
            (
                "content_version".to_owned(),
                Value::Text(version.to_owned()),
            ),
            (
                "schema_version".to_owned(),
                Value::Text(schema_version.to_owned()),
            ),
        ]);
        let notch_suffix = match notch_context {
            None => String::new(),
            Some(context @ ("sample" | "production")) => {
                pin.insert("notch_context".to_owned(), Value::Text(context.to_owned()));
                format!("-{context}")
            }
            Some(_) => {
                return Err(ProjectError::new(
                    "profile_notch_context",
                    "Choose Sample or Production notch dimensions.",
                ))
            }
        };
        let mut fields = BTreeMap::from([("factory_profile".to_owned(), Value::Object(pin))]);
        let (target, format, extension, size_suffix) = match &request.artifact {
            DraftExportArtifact::Dxf => {
                ("dxf-aama-named", "profile_dxf_draft", "dxf", String::new())
            }
            DraftExportArtifact::Hpgl { roll_width_um } => {
                fields.insert("roll_width_um".to_owned(), Value::Int(*roll_width_um));
                (
                    "plt",
                    "profile_hpgl_draft",
                    "plt",
                    format!("-{roll_width_um}um"),
                )
            }
            DraftExportArtifact::Pdf { layout } => {
                let layout = layout.token();
                fields.insert("layout".to_owned(), Value::Text(layout.to_owned()));
                (
                    "pdf-a0",
                    "profile_pdf_preview",
                    "pdf",
                    format!("-{}", layout.replace('_', "-")),
                )
            }
        };
        let path = format!(
            "exports/factory/{profile_id}/{version}{notch_suffix}{size_suffix}.{extension}"
        );
        Ok(ProfileArtifactOptions {
            target,
            format,
            path,
            fields,
        })
    }

    fn list_profile_editions(&mut self, session: &str) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        Ok(self
            .api
            .call("list_profile_editions", &Value::Object(BTreeMap::new()))?)
    }

    fn read_profile_edition(
        &mut self,
        session: &str,
        profile_id: String,
        version: String,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        Ok(self
            .api
            .read_profile_edition_for_display(&profile_id, &version)?)
    }

    fn inspect_profile_uncertainty(
        &mut self,
        session: &str,
        profile_id: String,
        version: String,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        let pin = Value::Object(BTreeMap::from([
            ("profile_id".to_owned(), Value::Text(profile_id)),
            ("content_version".to_owned(), Value::Text(version)),
        ]));
        Ok(sc_cli::profile_setup::edition_for_display(
            self.api.call("inspect_profile_uncertainty", &pin)?,
        ))
    }

    fn inspect_profile_format_policy(
        &mut self,
        session: &str,
        profile_id: String,
        version: String,
        target: String,
        stage: String,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        let args = Value::Object(BTreeMap::from([
            ("profile_id".to_owned(), Value::Text(profile_id)),
            ("content_version".to_owned(), Value::Text(version)),
            ("target".to_owned(), Value::Text(target)),
            ("stage".to_owned(), Value::Text(stage)),
        ]));
        Ok(sc_cli::profile_setup::edition_for_display(
            self.api.call("inspect_profile_format_policy", &args)?,
        ))
    }

    fn list_profile_evidence(
        &mut self,
        session: &str,
        profile_id: String,
        version: String,
        parameter: String,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        let pin = Value::Object(BTreeMap::from([
            ("profile_id".to_owned(), Value::Text(profile_id)),
            ("content_version".to_owned(), Value::Text(version)),
            ("parameter".to_owned(), Value::Text(parameter)),
        ]));
        Ok(sc_cli::profile_setup::edition_for_display(
            self.api.call("list_profile_evidence", &pin)?,
        ))
    }

    fn preview_profile_citations(
        &mut self,
        session: &str,
        change: &str,
    ) -> Result<Value, ProjectError> {
        self.preview_profile_change(session, change, "preview_profile_citations")
    }

    fn preview_profile_observation(
        &mut self,
        session: &str,
        draft: &str,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        self.reviewed_change = None;
        let args = sc_cli::profile_setup::parse_observation_editor_input(draft)
            .map_err(|message| ProjectError::new("profile_observation", message))?;
        let preview = self.api.call("preview_profile_observation", &args)?;
        let (review, display) = sc_cli::profile_setup::ObservationReview::from_preview(preview)
            .ok_or_else(|| {
                ProjectError::new(
                    "profile_observation",
                    "The observation preview is incomplete.",
                )
            })?;
        self.reviewed_change = Some(ReviewedProfileEdit::Observation(review));
        Ok(display)
    }

    fn preview_profile_withdrawal(
        &mut self,
        session: &str,
        draft: &str,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        self.reviewed_change = None;
        let args = sc_store::parse(draft)
            .map_err(|error| ProjectError::new("profile_withdrawal", error.to_string()))?;
        let preview = self.api.call("preview_profile_withdrawal", &args)?;
        let (review, display) = WithdrawalReview::from_preview(preview).ok_or_else(|| {
            ProjectError::new(
                "profile_withdrawal",
                "The withdrawal preview is incomplete.",
            )
        })?;
        self.reviewed_change = Some(ReviewedProfileEdit::Withdrawal(review));
        Ok(display)
    }

    fn save_reviewed_profile_withdrawal(
        &mut self,
        session: &str,
        token: &str,
    ) -> Result<String, ProjectError> {
        self.check_project_session(session)?;
        let revocation = self
            .reviewed_change
            .as_ref()
            .and_then(|review| match review {
                ReviewedProfileEdit::Withdrawal(withdrawal) => withdrawal.revocation_for(token),
                ReviewedProfileEdit::Edition(_) | ReviewedProfileEdit::Observation(_) => None,
            })
            .ok_or_else(|| {
                ProjectError::new(
                    "profile_review_stale",
                    "Preview the withdrawal again before saving it.",
                )
            })?;
        let receipt = self.api.save_profile_withdrawal(revocation.clone())?;
        self.reviewed_change = None;
        receipt
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_text)
            .map(str::to_owned)
            .ok_or_else(|| {
                ProjectError::new(
                    "profile_withdrawal",
                    "The withdrawal save returned no path.",
                )
            })
    }

    fn save_reviewed_profile_observation(
        &mut self,
        session: &str,
        token: &str,
    ) -> Result<String, ProjectError> {
        self.check_project_session(session)?;
        let observation = self
            .reviewed_change
            .as_ref()
            .and_then(|review| match review {
                ReviewedProfileEdit::Observation(observation) => observation.observation_for(token),
                ReviewedProfileEdit::Edition(_) | ReviewedProfileEdit::Withdrawal(_) => None,
            })
            .ok_or_else(|| {
                ProjectError::new(
                    "profile_review_stale",
                    "Preview the observation again before saving it.",
                )
            })?;
        let receipt = self.api.save_profile_observation(observation.clone())?;
        self.reviewed_change = None;
        receipt
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_text)
            .map(str::to_owned)
            .ok_or_else(|| {
                ProjectError::new(
                    "profile_observation",
                    "The observation save returned no path.",
                )
            })
    }

    fn preview_profile_parameter(
        &mut self,
        session: &str,
        change: &str,
    ) -> Result<Value, ProjectError> {
        self.preview_profile_change(session, change, "preview_profile_parameter")
    }

    fn preview_profile_targets(
        &mut self,
        session: &str,
        change: &str,
    ) -> Result<Value, ProjectError> {
        self.preview_profile_change(session, change, "preview_profile_targets")
    }

    fn preview_profile_rules(
        &mut self,
        session: &str,
        change: &str,
    ) -> Result<Value, ProjectError> {
        self.preview_profile_change(session, change, "preview_profile_rules")
    }

    fn preview_profile_change(
        &mut self,
        session: &str,
        change: &str,
        tool: &str,
    ) -> Result<Value, ProjectError> {
        self.check_project_session(session)?;
        self.reviewed_change = None;
        let change = parse_parameter_editor_input(change)
            .map_err(|error| ProjectError::new("profile_parameter", error.to_string()))?;
        let preview = self.api.call(tool, &change)?;
        let (review, display) = ParameterReview::from_preview(preview).ok_or_else(|| {
            ProjectError::new(
                "profile_parameter",
                "The proposed Factory Profile edition could not be read.",
            )
        })?;
        self.reviewed_change = Some(ReviewedProfileEdit::Edition(review));
        Ok(display)
    }

    fn save_reviewed_profile_parameter(
        &mut self,
        session: &str,
        token: &str,
    ) -> Result<String, ProjectError> {
        self.check_project_session(session)?;
        let profile = self
            .reviewed_change
            .as_ref()
            .and_then(|review| match review {
                ReviewedProfileEdit::Edition(edition) => edition.profile_for(token),
                ReviewedProfileEdit::Observation(_) | ReviewedProfileEdit::Withdrawal(_) => None,
            })
            .cloned()
            .ok_or_else(|| {
                ProjectError::new(
                    "profile_review_stale",
                    "Preview the edition change again before saving it.",
                )
            })?;
        let path = self.save_profile_edition(session, profile)?;
        self.reviewed_change = None;
        Ok(path)
    }

    fn save_profile_edition(
        &mut self,
        session: &str,
        profile: Value,
    ) -> Result<String, ProjectError> {
        self.check_project_session(session)?;
        let receipt = self.api.save_profile_edition(profile).map_err(|error| {
            let message = sc_cli::profile_setup::save_error_key(&error.code)
                .and_then(|key| {
                    let messages = sc_cli::profile_setup::messages()?;
                    sc_cli::profile_setup::render(&messages, key, None)
                })
                .unwrap_or(error.message);
            ProjectError::new(error.code, message)
        })?;
        receipt
            .as_object()
            .and_then(|record| record.get("result"))
            .and_then(Value::as_text)
            .map(str::to_owned)
            .ok_or_else(|| {
                ProjectError::new("profile_save", "The Factory Profile save returned no path.")
            })
    }
}

#[cfg(test)]
mod project_tests {
    use super::{
        inspected_draft, open_saved_project, unavailable_drawing, DraftExportArtifact,
        DraftExportRequest, DrawingStatus, GradingPath, OpenProject, ReleaseCandidateRequest,
    };
    use crate::production_check;
    use sc_store::{parse, DirectoryRepository, FilePath, MemoryRepository, Repository, Value};
    use std::{collections::BTreeMap, fs, path::PathBuf, time::SystemTime};

    struct Fixture {
        root: PathBuf,
        relative: String,
        path: PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn empty_fixture(label: &str) -> Fixture {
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
        let relative = format!("target/tmp/native-{label}-{}-{nonce}", std::process::id());
        let path = root.join(&relative);
        fs::create_dir(&path).expect("unique project directory");
        Fixture {
            root: root.to_path_buf(),
            relative,
            path,
        }
    }

    fn project_fixture(label: &str, with_drawing: bool) -> (Fixture, Value) {
        let fixture = empty_fixture(label);
        let repository = DirectoryRepository::new(&fixture.path).expect("project files");
        let session = parse(include_str!(
            "../../../conformance/reference-skirt/session.json"
        ))
        .expect("reference session");
        let mut fields = session.as_object().expect("session fields").clone();
        let original = fields["steps"].as_list().expect("reference steps");
        let mut steps = Vec::new();
        if with_drawing {
            steps.push(original[1].clone());
        }
        steps.push(original.last().expect("save").clone());
        fields.insert("steps".to_owned(), Value::List(steps));
        let reference = Value::Object(fields);
        sc_cli::replay(&reference, repository).expect("save the reference project");
        (fixture, reference)
    }

    #[test]
    fn authored_pieces_remain_available_when_drawing_is_unavailable() {
        let (fixture, _) = project_fixture("authored-list", true);
        let (summary, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open saved draft");
        let before = sc_viewer::project_to_image(&api.local_project_snapshot().expect("snapshot"))
            .expect("project image");
        let status = unavailable_drawing(
            &mut api,
            &summary.revision,
            "drawing unavailable".to_owned(),
        );
        let DrawingStatus::Unavailable {
            message,
            authored: Some(draft),
        } = status
        else {
            panic!("the authored list remains available");
        };
        assert_eq!(message, "drawing unavailable");
        assert_eq!(summary.revision, "0");
        assert_eq!(draft.size, "M");
        assert_eq!(draft.pieces.len(), 5);
        assert_eq!(draft.pieces[2].name, "skirt_back_left");
        assert_eq!(draft.pieces[2].mirror_of.as_deref(), Some("skirt_back_right"));
        assert_eq!(draft.pieces[2].quantity, 1);
        assert!(draft.pieces.iter().all(|piece| piece.cut_copies.is_empty()));
        assert_eq!(
            sc_viewer::project_to_image(&api.local_project_snapshot().expect("snapshot"))
                .expect("project image"),
            before
        );

        let (empty, _) = project_fixture("empty-authored-list", false);
        let (summary, mut api) =
            open_saved_project(&empty.root, &empty.relative).expect("open project");
        assert!(matches!(
            unavailable_drawing(&mut api, &summary.revision, "no draft".to_owned()),
            DrawingStatus::Unavailable { authored: None, .. }
        ));
    }

    #[test]
    fn named_cut_copies_remain_available_without_graphics() {
        let fixture = empty_fixture("published-copies");
        let repository = DirectoryRepository::new(&fixture.path).expect("project files");
        let session = parse(
            r#"{
          "format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV",
          "inputs":[{"token":"w","um":90000},{"token":"h","um":60000}],
          "recipe":"let a: length = 10 mm\n",
          "steps":[{
            "do":"draft","style":"panel","size":"M","pieces":[{
              "name":"panel","quantity":2,"start":["zero","zero"],"layer_index":2,
              "edges":[
                {"name":"bottom","to":["w","zero"],"width":"zero","corner":"miter"},
                {"name":"right","to":["w","h"],"width":"zero","corner":"miter"},
                {"name":"top","to":["zero","h"],"width":"zero","corner":"miter"},
                {"name":"left","to":["zero","zero"],"width":"zero","corner":"miter"}],
              "grain":[[["a","a"],["a","h"]]],
              "cut_copies":[{"name":"first cloth","orientation":"authored"},
                            {"name":"second cloth","orientation":"reflected"}],
              "cut_instructions":{"cutting_side":"face","mirroring":"mirrored_pairs",
                "fold_edge":null,"fabric":"Main cloth","colorway":"natural"}
            }],
            "release_materials":{"declarations":[{
              "id":"0000000000000000000000000A","source":"0000000000000000000000000B",
              "revision":7,"name":"Main cloth"}],
              "assignments":{"panel":{"material_id":"0000000000000000000000000A"}}}
          },{"do":"save"}]
        }"#,
        )
        .expect("bound panel");
        sc_cli::replay(&session, repository).expect("save the panel");
        let (summary, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open panel");
        assert!(inspected_draft(&mut api, "999").is_none());
        let status = unavailable_drawing(
            &mut api,
            &summary.revision,
            "drawing unavailable".to_owned(),
        );
        let record = serde_json::to_value(status).expect("webview receipt");
        let copies = record["authored"]["pieces"][0]["cut_copies"]
            .as_array()
            .expect("named copies");
        assert_eq!(copies.len(), 2);
        assert_eq!(copies[0]["name"], "first cloth");
        assert_eq!(copies[0]["orientation"], "authored");
        assert_eq!(copies[1]["name"], "second cloth");
        assert_eq!(copies[1]["orientation"], "reflected");
    }

    #[test]
    fn grading_uses_only_the_open_drafting_session() {
        let (fixture, reference) = project_fixture("regeneration", true);
        let (summary, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open the saved draft");
        api.call("draft_pattern", &Value::Object(BTreeMap::new()))
            .expect("draw the sample");
        let mut draft = OpenProject {
            session: 1,
            view: Some("1".to_owned()),
            api,
            reviewed_change: None,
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
        assert!(!fixture.path.join("exports").exists());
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
                fs::read(fixture.path.join(&file)).expect("saved export"),
                expected
            );
        }
        let saved_draft = fixture.path.join("draft.json");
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
        assert!(!fixture.path.join("exports/graded-refused.dxf").exists());
        assert!(!fixture
            .path
            .join("exports/graded-refused.dxf.record.json")
            .exists());
    }

    #[test]
    fn profile_dxf_draft_exports_the_current_drawing_and_rolls_back_a_refused_save() {
        let (fixture, _) = project_fixture("profile-dxf-draft", true);
        let (_, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open project");
        api.call("draft_pattern", &Value::Object(BTreeMap::new()))
            .expect("draw the saved pattern as the native window does");
        let mut project = OpenProject {
            session: 8,
            view: Some("1".to_owned()),
            api,
            reviewed_change: None,
        };
        let profile = r#"{"profile_id":"cutting-room","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"Example","product":"CAD","version_range":["12.x"]},"accepts":["dxf-aama-named"],
          "parameters":[
            {"name":"units","type":"enum","state":"known","domain":["mm"],"value":"mm"},
            {"name":"dxf_version_target","type":"enum","state":"known","domain":["r12"],"value":"r12"},
            {"name":"cut_sew_swap","type":"bool","state":"known","value":false},
            {"name":"seam_allowance_policy","type":"enum","state":"known","domain":["included","excluded"],"value":"included"}],
          "constraints_ast":[],"composition":{"precedence":["hard_restriction","factory_override","preference","default"]}}"#;
        let edition = project
            .save_profile_edition("8", parse(profile).expect("typed profile"))
            .expect("save the pinned edition");
        let edition_path = fixture.path.join(edition);
        let edition_bytes = fs::read(&edition_path).expect("edition bytes");
        let draft_path = fixture.path.join("draft.json");
        let drawing = fs::read(&draft_path).expect("current drawing");
        let export =
            |project: &mut OpenProject, session, view, notch_context: Option<&str>, replace| {
                project.export_profile_draft(
                    session,
                    view,
                    &DraftExportRequest {
                        profile_id: "cutting-room".to_owned(),
                        content_version: "1.0.0".to_owned(),
                        notch_context: notch_context.map(str::to_owned),
                        replace,
                        artifact: DraftExportArtifact::Dxf,
                    },
                )
            };
        assert_eq!(
            export(&mut project, "7", "1", None, false)
                .expect_err("older project")
                .code,
            "project_changed"
        );
        assert_eq!(
            export(&mut project, "8", "0", None, false)
                .expect_err("older drawing")
                .code,
            "drawing_changed"
        );
        let files = export(&mut project, "8", "1", None, false).expect("save draft and record");
        assert_eq!(
            files,
            [
                "exports/factory/cutting-room/1.0.0.dxf",
                "exports/factory/cutting-room/1.0.0.dxf.record.json"
            ]
        );
        let stored_path = fixture.path.join(&files[0]);
        let written = fs::read(&stored_path).expect("saved draft");
        let record = fs::read_to_string(fixture.path.join(&files[1])).expect("saved record");
        let parsed = parse(&record).expect("typed record");
        let fields = parsed.as_object().expect("record fields");
        assert_eq!(fields["approval"].as_text(), Some("unapproved"));
        let pin = fields["factory_format"].as_object().expect("profile pin");
        assert_eq!(pin["profile_id"].as_text(), Some("cutting-room"));
        assert_eq!(pin["content_version"].as_text(), Some("1.0.0"));
        assert_eq!(
            export(&mut project, "8", "1", None, false)
                .expect_err("protected output")
                .code,
            "would_overwrite"
        );

        let trace = project
            .api
            .call("trace", &Value::Null)
            .expect("current trace");
        fs::write(&draft_path, "{}").expect("simulate a newer drawing save");
        assert_eq!(
            export(&mut project, "8", "1", Some("sample"), false)
                .expect_err("stale disk")
                .code,
            "stale_project"
        );
        assert_eq!(
            project
                .api
                .call("trace", &Value::Null)
                .expect("trace after refusal"),
            trace
        );
        assert_eq!(
            fs::read_to_string(&draft_path).expect("newer disk drawing"),
            "{}"
        );
        fs::write(&draft_path, &drawing).expect("restore the checked drawing");
        assert_eq!(
            export(&mut project, "8", "1", None, true).expect("explicit replacement"),
            files
        );
        assert_eq!(fs::read(stored_path).expect("replacement bytes"), written);
        assert_eq!(
            fs::read_to_string(fixture.path.join(&files[1])).expect("replacement record"),
            record
        );
        assert_eq!(
            fs::read(edition_path).expect("saved edition"),
            edition_bytes
        );
        assert_eq!(fs::read(draft_path).expect("retained drawing"), drawing);
        for path in ["1.0.0-sample.dxf", "1.0.0-sample.dxf.record.json"] {
            assert!(!fixture
                .path
                .join("exports/factory/cutting-room")
                .join(path)
                .exists());
        }
    }

    #[test]
    fn profile_hpgl_draft_saves_the_exact_roll_and_pen_record() {
        let (fixture, _) = project_fixture("profile-hpgl-draft", true);
        let (_, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open project");
        api.call("draft_pattern", &Value::Object(BTreeMap::new()))
            .expect("draw the saved pattern");
        let mut project = OpenProject {
            session: 8,
            view: Some("1".to_owned()),
            api,
            reviewed_change: None,
        };
        let profile = r#"{"profile_id":"plotter","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"Example","product":"CAD","version_range":["1.x"]},"accepts":["plt"],
          "parameters":[
            {"name":"hpgl_pens","type":"pen_map","state":"assumed","value":{"draw":9,"cut":7,"notch":3,"drill":4}},
            {"name":"seam_allowance_policy","type":"enum","state":"known","domain":["included","excluded"],"value":"included"}],
          "constraints_ast":[],"composition":{"precedence":["hard_restriction","factory_override","preference","default"]}}"#;
        let edition = project
            .save_profile_edition("8", parse(profile).expect("typed plotter profile"))
            .expect("save the pinned edition");
        let edition_path = fixture.path.join(edition);
        let original = fs::read(&edition_path).expect("edition bytes");
        let draft_path = fixture.path.join("draft.json");
        let drawing = fs::read(&draft_path).expect("drawing bytes");
        let mut request: DraftExportRequest = serde_json::from_str(
            r#"{
            "profileId":"plotter","contentVersion":"1.0.0","notchContext":null,"replace":false,
            "artifact":{"format":"hpgl","rollWidthUm":2000125}
        }"#,
        )
        .expect("the request from the desktop form");
        let files = project
            .export_profile_draft("8", "1", &request)
            .expect("save plot and companion");
        assert_eq!(
            files,
            [
                "exports/factory/plotter/1.0.0-2000125um.plt",
                "exports/factory/plotter/1.0.0-2000125um.plt.record.json"
            ]
        );
        let plot = fs::read_to_string(fixture.path.join(&files[0])).expect("plot text");
        assert!(plot.contains("SP9;"));
        assert!(plot.contains("SP7;"));
        let record = fs::read_to_string(fixture.path.join(&files[1])).expect("plot record");
        let parsed = parse(&record).expect("typed record");
        let fields = parsed.as_object().expect("record fields");
        assert_eq!(fields["roll_width_um"].as_int(), Some(2_000_125));
        assert_eq!(fields["approval"].as_text(), Some("unapproved"));
        let pin = fields["factory_format"].as_object().expect("profile pin");
        assert_eq!(pin["profile_id"].as_text(), Some("plotter"));
        assert_eq!(pin["content_version"].as_text(), Some("1.0.0"));

        let trace = project
            .api
            .call("trace", &Value::Null)
            .expect("current trace");
        request.artifact = DraftExportArtifact::Hpgl { roll_width_um: 0 };
        assert!(project.export_profile_draft("8", "1", &request).is_err());
        assert_eq!(
            project
                .api
                .call("trace", &Value::Null)
                .expect("trace after refusal"),
            trace
        );
        assert_eq!(fs::read(edition_path).expect("original edition"), original);
        assert_eq!(fs::read(draft_path).expect("retained drawing"), drawing);
        for path in ["1.0.0-0um.plt", "1.0.0-0um.plt.record.json"] {
            assert!(!fixture
                .path
                .join("exports/factory/plotter")
                .join(path)
                .exists());
        }
    }

    #[test]
    fn profile_pdf_preview_saves_exact_layouts_at_true_scale() {
        let (fixture, _) = project_fixture("profile-pdf-preview", true);
        let (_, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open project");
        api.call("draft_pattern", &Value::Object(BTreeMap::new()))
            .expect("draw the saved pattern");
        let mut project = OpenProject {
            session: 8,
            view: Some("1".to_owned()),
            api,
            reviewed_change: None,
        };
        let profile = r#"{"profile_id":"paper-review","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"Example","product":"CAD","version_range":["1.x"]},"accepts":["pdf-a0"],
          "parameters":[{"name":"units","type":"enum","domain":["cm","mm"],"state":"known","value":"cm"}],
          "constraints_ast":[],"composition":{"precedence":["hard_restriction","factory_override","preference","default"]}}"#;
        let open = profile.replace("1.0.0", "1.1.0").replace(
            r#""state":"known","value":"cm""#,
            r#""state":"unknown","default":"cm","resolve":"ask_human""#,
        );
        for edition in [profile, &open] {
            project
                .save_profile_edition("8", parse(edition).expect("typed PDF profile"))
                .expect("save the pinned edition");
        }
        let draft_path = fixture.path.join("draft.json");
        let drawing = fs::read(&draft_path).expect("draft bytes");
        let request = |edition, layout| -> DraftExportRequest {
            serde_json::from_str(&format!(r#"{{"profileId":"paper-review","contentVersion":"{edition}","notchContext":null,"replace":false,
              "artifact":{{"format":"pdf","layout":"{layout}"}}}}"#)).expect("the request from the desktop form")
        };
        for (layout, sheet) in [
            ("a0", "a0"),
            ("a0_tiled", "a0"),
            ("a3_tiled", "a3"),
            ("a4_tiled", "a4"),
        ] {
            let files = project
                .export_profile_draft("8", "1", &request("1.0.0", layout))
                .expect("save preview and companion");
            let path = format!(
                "exports/factory/paper-review/1.0.0-{}.pdf",
                layout.replace('_', "-")
            );
            assert_eq!(files, [path.clone(), format!("{path}.record.json")]);
            assert!(fs::read(fixture.path.join(&files[0]))
                .expect("PDF bytes")
                .starts_with(b"%PDF-"));
            let record = fs::read_to_string(fixture.path.join(&files[1])).expect("record text");
            let record = parse(&record).expect("typed record");
            let record = record.as_object().expect("record fields");
            assert_eq!(record["sheet"].as_text(), Some(sheet));
            assert_eq!(record["scale"].as_text(), Some("true_scale_never_rescaled"));
            assert_eq!(record["scale_square_um"].as_int(), Some(100_000));
            assert_eq!(
                record["scale_square_label"].as_text(),
                Some("scale square: 10 cm on each side")
            );
            assert_eq!(record["approval"].as_text(), Some("unapproved"));
        }
        let trace = project
            .api
            .call("trace", &Value::Null)
            .expect("current trace");
        let refused = project
            .export_profile_draft("8", "1", &request("1.1.0", "a4_tiled"))
            .expect_err("offered units do not authorize a preview");
        assert_eq!(refused.code, "release_unknown_blocking");
        assert!(refused.message.contains("parameters[units].value"));
        assert_eq!(
            project
                .api
                .call("trace", &Value::Null)
                .expect("trace after refusal"),
            trace
        );
        assert_eq!(fs::read(draft_path).expect("retained drawing"), drawing);
        for path in ["1.1.0-a4-tiled.pdf", "1.1.0-a4-tiled.pdf.record.json"] {
            assert!(!fixture
                .path
                .join("exports/factory/paper-review")
                .join(path)
                .exists());
        }
    }

    #[test]
    fn quote_preview_checks_the_open_session_and_drawing_without_writing() {
        let (fixture, _) = project_fixture("quote-preview", true);
        let (_, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open project");
        api.call("draft_pattern", &Value::Null)
            .expect("draw the saved pattern");
        let before = sc_viewer::project_to_image(&api.local_project_snapshot().expect("snapshot"))
            .expect("project image");
        let expected = api
            .call("preview_quote_pack", &Value::Null)
            .expect("API quote preview");
        let expected = expected.as_object().expect("quote receipt")["result"].clone();
        let mut project = OpenProject {
            session: 8,
            view: Some("1".to_owned()),
            api,
            reviewed_change: None,
        };

        assert_eq!(
            project
                .preview_quote_pack("7", "1", Some("{"))
                .expect_err("older project")
                .code,
            "project_changed"
        );
        assert_eq!(
            project
                .preview_quote_pack("8", "0", Some("{"))
                .expect_err("older drawing")
                .code,
            "drawing_changed"
        );
        let preview = project
            .preview_quote_pack("8", "1", None)
            .expect("current quote");
        assert_eq!(
            preview,
            sc_cli::profile_setup::edition_for_display(expected)
        );
        assert_eq!(
            preview.as_object().expect("quote report")["package_completeness"].as_text(),
            Some("blocked")
        );
        assert_eq!(
            project
                .preview_quote_pack("8", "1", Some("[]"))
                .expect_err("settings must be an object")
                .code,
            "invalid_input"
        );
        let after = project
            .api
            .local_project_snapshot()
            .expect("preview snapshot");
        assert_eq!(
            sc_viewer::project_to_image(&after).expect("project image"),
            before
        );
        assert!(!fixture.path.join("exports").exists());
    }

    #[test]
    fn quote_save_persists_both_documents_and_refuses_a_conflict() {
        let fixture = empty_fixture("quote-save");
        let session = parse(r#"{
          "format":1, "design":"01ARZ3NDEKTSV4RRFFQ69G5FAV",
          "inputs":[{"token":"body_w", "um":80000}],
          "recipe":"let ease: length = 10 mm\nlet w: length = body_w + ease\nlet h: length = 60 mm\n",
          "steps":[{"do":"draft", "style":"Panel", "size":"M",
          "sizes":{"sample":"M", "list":[{"name":"S","inputs":{"body_w":75000}}, {"name":"M"}]},
          "pieces":[{
            "name":"panel", "quantity":1, "start":["zero","zero"], "grain":[[["ease","ease"],["ease","h"]]],
            "edges":[{"name":"bottom","to":["w","zero"],"width":"ease","corner":"miter"},
              {"to":["w","h"],"width":"ease","corner":"miter"},
              {"to":["zero","h"],"width":"ease","corner":"miter"},
              {"to":["zero","zero"],"width":"ease","corner":"miter"}]
          }, {"name":"back","quantity":1,"mirror_of":"panel"}],
          "release_materials":{
            "assignments":{
              "panel":{"material_id":"0000000000000000000000000C"},
              "back":{"material_id":"0000000000000000000000000C"}
            },
            "declarations":[{"id":"0000000000000000000000000C", "name":"Main cloth",
              "revision":1, "source":"0000000000000000000000000D"}]
          },
          "release_ease":{"id":"0000000000000000000000000A", "source":"0000000000000000000000000B", "revision":1,
            "mappings":[{"body":"body_w", "garment_pom":"w", "ease":"ease", "fit":"semi", "measurement":{
              "landmarks":["left side","right side"], "procedure":"Measure flat.", "tolerance_um":1000
            }}]},
          "seams":[{"name":"side", "stitch":{"type":"301 lockstitch","spi":10},
            "a":{"piece":"panel","from":{"edge":"bottom","at":"0"},"to":{"edge":"bottom","at":"1"}},
            "b":{"piece":"back","from":{"edge":"bottom","at":"0"},"to":{"edge":"bottom","at":"1"}}}],
          "buttons":[{"name":"waist","size":"ease","policy":["zero"],
            "button":{"piece":"panel","at":["ease","ease"]},
            "hole":{"piece":"back","at":["-ease","ease"],"toward":["-w","ease"]}}],
          "quote_issue":{"style_id":"P1", "version":"sample A", "issue_date":"2026-12-04"},
          "release_notions":[{"closure":"waist","kind":"button","quantity":1}]}, {"do":"save"}]
        }"#).expect("authored quote fixture");
        let repository = DirectoryRepository::new(&fixture.path).expect("project files");
        sc_cli::replay(&session, repository).expect("save the drafted project");
        let reopen = || {
            let (_, mut api) =
                open_saved_project(&fixture.root, &fixture.relative).expect("open project");
            api.call("draft_pattern", &Value::Null)
                .expect("draw the saved project");
            OpenProject {
                session: 8,
                view: Some("1".to_owned()),
                api,
                reviewed_change: None,
            }
        };
        let mut project = reopen();
        assert_eq!(
            project
                .save_quote_pack("8", "0", Some(r#"{"order_quantities":{"M":1}}"#))
                .expect_err("older drawing")
                .code,
            "drawing_changed"
        );
        assert!(!fixture.path.join("exports").exists());
        let preview = project
            .api
            .call("preview_quote_pack", &Value::Null)
            .expect("canonical quote");
        let canonical = preview.as_object().expect("preview receipt")["result"].to_text();
        let receipt = project
            .save_quote_pack("8", "1", None)
            .expect("save the checked quote");
        let fields = receipt.as_object().expect("save receipt");
        assert_eq!(fields["approval"].as_text(), Some("unapproved"));
        let json = fixture
            .path
            .join(fields["path"].as_text().expect("JSON path"));
        let html = fixture
            .path
            .join(fields["document_path"].as_text().expect("HTML path"));
        let json_bytes = fs::read(&json).expect("saved canonical JSON");
        let html_bytes = fs::read(&html).expect("saved printable HTML");
        assert_eq!(json_bytes, canonical.as_bytes());
        assert_eq!(
            fields["sha256"].as_text(),
            Some(sc_store::sha256_hex(&json_bytes).as_str())
        );
        assert_eq!(
            fields["document_sha256"].as_text(),
            Some(sc_store::sha256_hex(&html_bytes).as_str())
        );
        let printable = std::str::from_utf8(&html_bytes).expect("HTML text");
        for expected in [
            "<dt>Style ID</dt><dd>P1</dd><dt>Version</dt><dd>sample A</dd>",
            "<dt>Issue date</dt><dd>2026-12-04</dd>",
            "<td>panel</td><td>M</td><td>1</td><td>Main cloth</td>",
            "<td>S</td><td>w</td><td>85</td>",
            "<td>M</td><td>w</td><td>90</td>",
            "Measure flat.",
            "<td>side</td><td>panel</td><td>back</td><td>301 lockstitch</td><td>10</td>",
            "<td>panel</td><td>1</td><td>bottom</td><td>10</td><td>miter</td>",
            "<td>waist</td><td>button</td><td>1</td>",
        ] {
            assert!(printable.contains(expected), "missing quote content: {expected}");
        }
        assert_eq!(
            reopen()
                .save_quote_pack("8", "1", None)
                .expect("repeat the save"),
            receipt
        );

        let order = r#"{"order_quantities":{"M":9007199254740993}}"#;
        let draft_path = fixture.path.join("draft.json");
        let draft = fs::read(&draft_path).expect("draft before order");
        let order_preview = project
            .preview_quote_pack("8", "1", Some(order))
            .expect("preview order quantities");
        let order_counts = &order_preview.as_object().expect("quote")["order_quantities"];
        assert_eq!(
            order_counts.as_object().expect("counts")["total_quantity"].as_text(),
            Some("9007199254740993")
        );
        assert_eq!(fs::read(&draft_path).expect("draft after preview"), draft);
        let before = project.api.recording();
        let steps = before.as_ref().expect("recording").as_object().expect("session")["steps"]
            .as_list().expect("recorded steps");
        assert_eq!(steps.last(), Some(&parse(
            r#"{"do":"preview_quote_pack","order_quantities":{"M":9007199254740993}}"#,
        ).expect("exact preview request")));
        let invalid = project
            .save_quote_pack("8", "1", Some(r#"{"order_quantities":{"L":1}}"#))
            .expect_err("unknown order size");
        assert_eq!(invalid.field.as_deref(), Some("order_quantities"));
        assert_eq!(project.api.recording(), before);
        let ordered = project
            .save_quote_pack("8", "1", Some(order))
            .expect("save ordered quote");
        let order_files = ordered.as_object().expect("order receipt");
        assert_ne!(order_files["path"], fields["path"]);
        let order_json = fixture
            .path
            .join(order_files["path"].as_text().expect("order data path"));
        let order_html = fixture.path.join(
            order_files["document_path"].as_text().expect("order HTML path"),
        );
        let data = fs::read_to_string(order_json).expect("saved order data");
        let printable = fs::read_to_string(order_html).expect("saved order document");
        assert!(data.contains(r#""total_quantity": 9007199254740993"#));
        assert!(printable.contains("<td>M</td><td>9007199254740993</td>"));
        assert_eq!(
            sc_store::sha256_hex(data.as_bytes()),
            order_files["sha256"].as_text().expect("data digest")
        );
        assert_eq!(
            sc_store::sha256_hex(printable.as_bytes()),
            order_files["document_sha256"].as_text().expect("HTML digest")
        );
        assert_eq!(fs::read(draft_path).expect("draft after order"), draft);
        assert_eq!(
            reopen()
                .save_quote_pack("8", "1", Some(order))
                .expect("repeat order"),
            ordered
        );

        fs::write(&html, b"existing quote review").expect("conflicting local document");
        let mut changed = reopen();
        let trace = changed.api.recording();
        assert_eq!(
            changed
                .save_quote_pack("8", "1", None)
                .expect_err("quote file conflict")
                .code,
            "quote_pack_conflict"
        );
        assert_eq!(changed.api.recording(), trace);
        assert_eq!(
            fs::read(html).expect("retained conflict"),
            b"existing quote review"
        );
        assert_eq!(fs::read(json).expect("retained quote data"), json_bytes);
    }

    #[test]
    fn production_check_uses_the_open_drawing_without_writing_exports() {
        let (fixture, _) = project_fixture("profile-production-check", true);
        let (_, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("open project");
        api.call("draft_pattern", &Value::Object(BTreeMap::new()))
            .expect("draw the saved pattern");
        let mut project = OpenProject {
            session: 8,
            view: Some("1".to_owned()),
            api,
            reviewed_change: None,
        };
        let profile = r#"{"profile_id":"cutting-room","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"Example","product":"CAD","version_range":["1.x"]},"accepts":["dxf-aama-named","plt","pdf-a0"],
          "parameters":[
            {"name":"units","type":"enum","domain":["mm","cm"],"state":"known","value":"mm"},
            {"name":"dxf_version_target","type":"enum","domain":["r12"],"state":"known","value":"r12"},
            {"name":"cut_sew_swap","type":"bool","state":"known","value":false},
            {"name":"hpgl_pens","type":"pen_map","state":"known","value":{"draw":9,"cut":7,"notch":3,"drill":4}},
            {"name":"max_cutting_width_mm","type":"f32","state":"choice","domain":[1,5000]},
            {"name":"seam_allowance_policy","type":"enum","state":"known","domain":["included","excluded"],"value":"included"}],
          "constraints_ast":[],"composition":{"precedence":["hard_restriction","factory_override","preference","default"]}}"#;
        let open = profile.replace("1.0.0", "1.1.0").replace(
            r#""domain":["mm","cm"],"state":"known","value":"mm""#,
            r#""domain":["mm","cm"],"state":"unknown","default":"mm","resolve":"ask_human""#,
        );
        for edition in [profile, &open] {
            project
                .save_profile_edition("8", parse(edition).expect("typed profile"))
                .expect("save the pinned edition");
        }
        let manifest = fs::read(fixture.path.join("project.json")).expect("saved project");
        let trace = project
            .api
            .call("trace", &Value::Null)
            .expect("current trace");
        let request = |edition, artifact| -> DraftExportRequest {
            serde_json::from_str(&format!(r#"{{"profileId":"cutting-room","contentVersion":"{edition}","notchContext":"sample",
                "replace":true,"artifact":{artifact}}}"#)).expect("the request from the desktop form")
        };
        let dxf = r#"{"format":"dxf"}"#;
        let check = |session: &str, view: &str, request: &DraftExportRequest, preview_manifest| {
            let input = project.production_check_input(session, view, request, preview_manifest)?;
            let output = production_check::check(&input).expect("run the isolated worker input");
            production_check::report(output)
        };
        assert_eq!(
            check("7", "1", &request("1.0.0", dxf), false)
                .expect_err("older project")
                .code,
            "project_changed"
        );
        assert_eq!(
            check("8", "0", &request("1.0.0", dxf), true)
                .expect_err("older drawing")
                .code,
            "drawing_changed"
        );
        for (artifact, extension) in [
            (dxf, "dxf"),
            (r#"{"format":"hpgl","rollWidthUm":2000125}"#, "plt"),
            (r#"{"format":"pdf","layout":"a4_tiled"}"#, "pdf"),
        ] {
            let report = check("8", "1", &request("1.0.0", artifact), false)
                .expect("check current draft and profile");
            let fields = report.as_object().expect("production fields");
            assert_eq!(
                fields["artifact_policy_stage"].as_text(),
                Some("production")
            );
            assert_eq!(fields["approval"].as_text(), Some("unapproved"));
            let hashes = fields["artifact_hashes"]
                .as_object()
                .expect("checked files");
            let path = format!("artifacts/pattern.{extension}");
            assert_eq!(hashes.len(), 2);
            assert!(hashes.contains_key(&path));
            assert!(hashes.contains_key(&format!("{path}.record.json")));
            if extension == "dxf" {
                let choices = fields["factory_candidate_fields"]
                    .as_object()
                    .expect("geometry choices");
                let width = choices["max_cutting_width_mm"]
                    .as_object()
                    .expect("fitting width");
                assert_eq!(width["value"].as_text(), Some("5000"));
            }
            let manifest = check("8", "1", &request("1.0.0", artifact), true)
                .expect("preview the same current draft and profile");
            let manifest = manifest.as_object().expect("manifest fields");
            assert_eq!(manifest.len(), 9);
            assert_eq!(manifest["artifact_hashes"], fields["artifact_hashes"]);
            let validation = manifest["validation_results"]
                .as_object()
                .expect("validation");
            assert_eq!(
                validation["package_completeness"].as_text(),
                Some("pending")
            );
        }
        let refusal = check("8", "1", &request("1.1.0", dxf), true)
            .expect_err("offered units do not authorize production");
        assert_eq!(refusal.field.as_deref(), Some("parameters[units]"));
        let blocked = project
            .prepare_release_candidate(
                "8",
                "1",
                &ReleaseCandidateRequest::Single(request("1.0.0", dxf)),
            )
            .expect_err("production inputs do not supply a complete construction");
        assert_eq!(blocked.code, "release_incomplete");
        assert_eq!(blocked.field.as_deref(), Some("unresolved_assumptions"));
        let selection = serde_json::from_str::<ReleaseCandidateRequest>(
            r#"{"artifacts":[
              {"profileId":"cutting-room","contentVersion":"1.0.0","notchContext":"sample",
               "replace":true,"artifact":{"format":"dxf"}},
              {"profileId":"cutting-room","contentVersion":"1.0.0","notchContext":null,
               "replace":false,"artifact":{"format":"dxf"}}]}"#,
        )
        .expect("decode selected desktop targets");
        let refused = project
            .prepare_release_candidate("8", "1", &selection)
            .expect_err("two requests cannot write the same candidate members");
        assert_eq!(refused.code, "release_member_collision");
        assert_eq!(refused.field.as_deref(), Some("artifacts[1]"));
        assert!(serde_json::from_str::<ReleaseCandidateRequest>(
            r#"{"artifacts":[],"artifact":{"format":"dxf"}}"#,
        )
        .is_err());
        assert_eq!(
            project
                .api
                .call("trace", &Value::Null)
                .expect("trace after checking"),
            trace
        );
        assert_eq!(
            fs::read(fixture.path.join("project.json")).expect("retained manifest"),
            manifest
        );
        assert!(!fixture.path.join("exports").exists());
        assert!(!fixture.path.join("artifacts").exists());
        assert!(!fixture.path.join("release-candidates").exists());
    }

    #[test]
    fn profile_format_policy_reads_the_pinned_edition_before_export() {
        let (fixture, _) = project_fixture("profile-format-policy", false);
        let (_, api) = open_saved_project(&fixture.root, &fixture.relative).expect("open project");
        let mut project = OpenProject {
            session: 8,
            view: None,
            api,
            reviewed_change: None,
        };
        let profile = r#"{"profile_id":"cutting-room","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"Example","product":"CAD","version_range":["13.x"]},"accepts":["pdf-a0"],
          "parameters":[{"name":"units","type":"enum","state":"unknown","domain":["mm","cm"],"default":"mm","resolve":"ask_human"}],
          "constraints_ast":[],"composition":{"precedence":["hard_restriction","factory_override","preference","default"]}}"#;
        let path = project
            .save_profile_edition("8", parse(profile).expect("profile"))
            .expect("save edition");
        let path = fixture.path.join(path);
        let prior = fs::read(&path).expect("saved edition bytes");
        let trace = project.api.call("trace", &Value::Null).expect("trace");
        let mut check = |session, version: &str, stage: &str| {
            project.inspect_profile_format_policy(
                session,
                "cutting-room".to_owned(),
                version.to_owned(),
                "pdf-a0".to_owned(),
                stage.to_owned(),
            )
        };
        assert_eq!(
            check("7", "1.0.0", "preview")
                .expect_err("earlier project")
                .code,
            "project_changed"
        );
        assert!(check("8", "2.0.0", "preview").is_err());
        assert_eq!(
            check("8", "1.0.0", "draft")
                .expect_err("unsupported stage")
                .code,
            "profile_format_policy_unsupported"
        );
        for stage in ["preview", "production"] {
            let report = check("8", "1.0.0", stage).expect("inspect PDF units");
            let report = report.as_object().expect("policy report");
            assert_eq!(report["content_version"].as_text(), Some("1.0.0"));
            assert_eq!(report["stage"].as_text(), Some(stage));
            let fields = report["format_fields"].as_list().expect("format fields");
            assert_eq!(fields.len(), 1);
            let units = fields[0].as_object().expect("unit decision");
            assert_eq!(units["disposition"].as_text(), Some("block"));
            assert_eq!(units["resolution"].as_text(), Some("ask_human"));
            let declaration = units["parameter"].as_object().expect("unit declaration");
            assert_eq!(declaration["name"].as_text(), Some("units"));
            assert_eq!(declaration["default"].as_text(), Some("mm"));
            assert!(!declaration.contains_key("value"));
        }
        assert_eq!(
            project.api.call("trace", &Value::Null).expect("trace"),
            trace
        );
        assert_eq!(fs::read(path).expect("edition after inspection"), prior);
        assert!(!fixture.path.join("exports").exists());
        assert!(!fixture.path.join("artifacts").exists());
    }

    #[test]
    fn profile_citation_review_saves_an_exact_edition_to_the_open_project() {
        let (fixture, _) = project_fixture("profile-citations", false);
        let original = r#"{"profile_id":"cutting-room","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"Example","product":"CAD","version_range":["13.x"]},"accepts":["dxf-aama-named"],
          "parameters":[{"name":"max_cutting_width_mm","type":"f32","state":"known","value":9223372036854775807}],
          "constraints_ast":[{"ast_version":1,"id":"positive-width","scope":"profile","status":"hard",
            "provenance":["Receiver manual"],"template":[{"text":"The cutting width must be positive."}],
            "condition":{"op":"compare","relation":"gt","left":{"terms":[{"parameter":"max_cutting_width_mm","coefficient":1}],"constant":0},
              "right":{"terms":[],"constant":0,"unit":"mm"}}}],
          "composition":{"precedence":["hard_restriction","factory_override","preference","default"]}}"#;
        let observation = r#"{"schema_version":1,"id":"ev:width","claim":{"profile_id":"cutting-room","content_version":"1.0.0","parameter":"max_cutting_width_mm","value":9223372036854775807},"system":{"vendor":"Example","product":"CAD","version":"13.2"},"target":"dxf-aama-named","import_settings":{"units":"mm"},"artifact_hashes":{"exports/skirt.dxf":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},"procedure":"Inspect the synthetic cutting width","observer":"Fixture","date":"2026-12-04","result":"accepted"}"#;
        let other = observation
            .replace("ev:width", "ev:other")
            .replace("9223372036854775807", "1500");
        let ledger = format!(
            r#"{{"schema_version":1,"events":[{{"observation":{observation}}},{{"observation":{other}}}]}}"#
        );
        let ledger_path = fixture.path.join("profiles/evidence.json");
        fs::create_dir(fixture.path.join("profiles")).expect("private profile folder");
        fs::write(&ledger_path, &ledger).expect("save the fixture ledger");
        let (_, api) = open_saved_project(&fixture.root, &fixture.relative).expect("open project");
        let mut project = OpenProject {
            session: 8,
            view: None,
            api,
            reviewed_change: None,
        };
        let prior = project
            .save_profile_edition("8", parse(original).expect("base edition"))
            .expect("save base edition");
        let prior_path = fixture.path.join(prior);
        let prior_bytes = fs::read(&prior_path).expect("base bytes");
        let list = |project: &mut OpenProject, session| {
            project.list_profile_evidence(
                session,
                "cutting-room".to_owned(),
                "1.0.0".to_owned(),
                "max_cutting_width_mm".to_owned(),
            )
        };
        assert_eq!(
            list(&mut project, "7").expect_err("stale session").code,
            "project_changed"
        );
        let observations = list(&mut project, "8").expect("list evidence").to_text();
        assert!(observations.contains("\"id\": \"ev:width\""));
        assert!(observations.contains("\"value\": \"9223372036854775807\""));
        assert!(!observations.contains("ev:other"));

        let withdrawal = r#"{"revocation":{"id":"ev:withdrawal","revokes":"ev:width","observer":"Fixture","date":"2026-12-04","reason":"Receiver run withdrawn"}}"#;
        let trace = project.api.call("trace", &Value::Null).expect("trace");
        let uncertainty = |project: &mut OpenProject, session| {
            project.inspect_profile_uncertainty(
                session,
                "cutting-room".to_owned(),
                "1.0.0".to_owned(),
            )
        };
        assert_eq!(
            uncertainty(&mut project, "7")
                .expect_err("stale session")
                .code,
            "project_changed"
        );
        let report = uncertainty(&mut project, "8").expect("current uncertainty");
        let fields = report.as_object().expect("uncertainty report")["fields"]
            .as_list()
            .expect("saved fields");
        let width = fields[0].as_object().expect("cutting width field");
        assert_eq!(
            width["parameter"].as_object().expect("saved declaration")["value"].as_text(),
            Some("9223372036854775807")
        );
        let scopes = width["evidence_scopes"].as_list().expect("observed widths");
        assert_eq!(scopes.len(), 2);
        for (value, matches) in [("9223372036854775807", true), ("1500", false)] {
            assert!(scopes.iter().any(|entry| {
                let entry = entry.as_object().expect("claim report");
                let scope = entry["scope"].as_object().expect("exact claim scope");
                let claim = scope["claim"].as_object().expect("observed claim");
                claim["value"].as_text() == Some(value)
                    && entry["matches_value"] == Value::Bool(matches)
            }));
        }
        assert_eq!(
            project.api.call("trace", &Value::Null).expect("trace"),
            trace
        );
        assert_eq!(
            fs::read(&prior_path).expect("original edition"),
            prior_bytes
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).expect("original ledger"),
            ledger
        );
        assert_eq!(
            project
                .preview_profile_withdrawal("7", withdrawal)
                .expect_err("stale session")
                .code,
            "project_changed"
        );
        let proposal = project
            .preview_profile_withdrawal("8", withdrawal)
            .expect("preview the active withdrawal");
        let fields = proposal.as_object().expect("withdrawal fields");
        let request = parse(withdrawal).expect("withdrawal request");
        assert_eq!(
            fields["revocation"],
            request.as_object().expect("request fields")["revocation"]
        );
        assert_eq!(fields["path"].as_text(), Some("profiles/evidence.json"));
        assert_eq!(
            fields["observation"],
            sc_cli::profile_setup::edition_for_display(
                parse(observation).expect("original evidence")
            )
        );
        for (invalid, code) in [
            (
                withdrawal.replace("ev:width", "ev:absent"),
                "evidence_link_missing",
            ),
            (
                withdrawal.replace("ev:withdrawal", "ev:width"),
                "evidence_id_used",
            ),
            (
                withdrawal.replace("2026-12-04", "2026-02-31"),
                "profile_field_malformed",
            ),
        ] {
            assert_eq!(
                project
                    .preview_profile_withdrawal("8", &invalid)
                    .expect_err("invalid withdrawal")
                    .code,
                code
            );
        }
        assert_eq!(
            project.api.call("trace", &Value::Null).expect("trace"),
            trace
        );
        assert_eq!(
            list(&mut project, "8")
                .expect("list after review")
                .to_text(),
            observations
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).expect("ledger bytes"),
            ledger
        );
        assert_eq!(fs::read(&prior_path).expect("edition bytes"), prior_bytes);

        let draft = observation.replace("ev:width", "ev:review").replace(
            "\"value\":9223372036854775807",
            "\"value\":\"9223372036854775807\"",
        );
        let draft = format!(r#"{{"observation":{draft}}}"#);
        assert_eq!(
            project
                .preview_profile_observation("7", &draft)
                .expect_err("stale session")
                .code,
            "project_changed"
        );
        let candidate = project
            .preview_profile_observation("8", &draft)
            .expect("preview the exact observation");
        let candidate = candidate.as_object().expect("observation preview");
        assert_eq!(candidate["path"].as_text(), Some("profiles/evidence.json"));
        assert!(candidate["observation"]
            .to_text()
            .contains("\"value\": \"9223372036854775807\""));
        let wrong_receiver = draft.replace("13.2", "12.2");
        assert_eq!(
            project
                .preview_profile_observation("8", &wrong_receiver)
                .expect_err("different receiver")
                .code,
            "profile_evidence_scope"
        );
        let malformed = draft.replace(
            r#""import_settings":{"units":"mm"}"#,
            r#""import_settings":"[""#,
        );
        let failure = project
            .preview_profile_observation("8", &malformed)
            .expect_err("malformed settings");
        assert_eq!(failure.code, "profile_observation");
        assert!(failure.message.contains("Import settings"));
        assert_eq!(
            fs::read_to_string(&ledger_path).expect("unchanged ledger"),
            ledger
        );

        let change = r#"{"profile_id":"cutting-room","content_version":"1.0.0","next_content_version":"1.1.0","citations":{"parameter":"max_cutting_width_mm","evidence":["ev:width"]}}"#;
        let proposal = project
            .preview_profile_citations("8", change)
            .expect("preview");
        let token = proposal.as_object().expect("proposal")["review"]
            .as_text()
            .expect("review token");
        let next_path = fixture.path.join("profiles/cutting-room/1.1.0.json");
        assert!(!next_path.exists());
        let invalid = change.replace("ev:width", "ev:other");
        assert_eq!(
            project
                .preview_profile_citations("8", &invalid)
                .expect_err("different value")
                .code,
            "profile_evidence_scope"
        );
        assert_eq!(
            project
                .save_reviewed_profile_parameter("8", token)
                .expect_err("stale review")
                .code,
            "profile_review_stale"
        );
        let proposal = project
            .preview_profile_citations("8", change)
            .expect("review again");
        let token = proposal.as_object().expect("proposal")["review"]
            .as_text()
            .expect("review token");
        assert_eq!(
            project
                .save_reviewed_profile_parameter("8", token)
                .expect("save review"),
            "profiles/cutting-room/1.1.0.json"
        );
        let expected = original.replace("1.0.0", "1.1.0").replace(
            "\"value\":9223372036854775807",
            "\"value\":9223372036854775807,\"evidence\":[\"ev:width\"]",
        );
        let expected = parse(&expected).expect("expected saved edition");
        assert_eq!(
            fs::read_to_string(next_path).expect("saved edition"),
            expected.to_text()
        );
        assert_eq!(
            fs::read(&prior_path).expect("original edition"),
            prior_bytes
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).expect("original ledger"),
            ledger
        );
        let (_, mut api) = open_saved_project(&fixture.root, &fixture.relative).expect("reopen");
        let read =
            parse(r#"{"profile_id":"cutting-room","content_version":"1.1.0"}"#).expect("pin");
        let reopened = api
            .call("read_profile_edition", &read)
            .expect("reopen edition");
        assert_eq!(
            reopened.as_object().expect("edition reply")["profile"],
            expected
        );

        let candidate = project
            .preview_profile_observation("8", &draft)
            .expect("review observation");
        let token = candidate.as_object().expect("observation preview")["review"]
            .as_text()
            .expect("review token");
        assert_eq!(
            project
                .save_reviewed_profile_observation("7", token)
                .expect_err("older project")
                .code,
            "project_changed"
        );
        assert_eq!(
            project
                .save_reviewed_profile_observation("8", "wrong-token")
                .expect_err("older review")
                .code,
            "profile_review_stale"
        );
        let parallel = observation.replace("ev:width", "ev:parallel");
        let concurrent = format!(
            r#"{{"schema_version":1,"events":[{{"observation":{observation}}},{{"observation":{other}}},{{"observation":{parallel}}}]}}"#
        );
        fs::write(&ledger_path, &concurrent).expect("simulate a newer ledger save");
        let trace = project
            .api
            .call("trace", &Value::Null)
            .expect("baseline trace");
        assert_eq!(
            project
                .save_reviewed_profile_observation("8", token)
                .expect_err("stale project save")
                .code,
            "stale_project"
        );
        assert_eq!(
            project
                .api
                .call("trace", &Value::Null)
                .expect("after refused save"),
            trace
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).expect("concurrent ledger"),
            concurrent
        );
        fs::write(&ledger_path, &ledger).expect("restore verified test fixture");
        assert_eq!(
            project
                .save_reviewed_profile_observation("8", token)
                .expect("save on the original project"),
            "profiles/evidence.json"
        );
        assert_eq!(
            project
                .save_reviewed_profile_observation("8", token)
                .expect_err("review was consumed")
                .code,
            "profile_review_stale"
        );
        let retained = parse(&ledger).expect("original ledger");
        let current = parse(&fs::read_to_string(&ledger_path).expect("new ledger"))
            .expect("parse new ledger");
        let old_events = retained.as_object().expect("original ledger")["events"]
            .as_list()
            .expect("old events");
        let events = current.as_object().expect("saved ledger")["events"]
            .as_list()
            .expect("saved events");
        assert_eq!(events.len(), old_events.len() + 1);
        assert!(events.starts_with(old_events));
        let saved_observation =
            parse(&observation.replace("ev:width", "ev:review")).expect("exact observation");
        assert_eq!(
            events
                .last()
                .expect("appended event")
                .as_object()
                .expect("event fields")["observation"],
            saved_observation
        );
        assert_eq!(
            fs::read(&prior_path).expect("original edition"),
            prior_bytes
        );
        let (_, mut api) = open_saved_project(&fixture.root, &fixture.relative)
            .expect("reopen the updated ledger");
        let pin = parse(r#"{"profile_id":"cutting-room","content_version":"1.0.0","parameter":"max_cutting_width_mm"}"#).expect("exact field pin");
        let listed = api
            .call("list_profile_evidence", &pin)
            .expect("reopen observation");
        assert!(listed.to_text().contains("\"id\": \"ev:review\""));

        let candidate = project
            .preview_profile_withdrawal("8", withdrawal)
            .expect("review withdrawal");
        let token = candidate.as_object().expect("withdrawal preview")["review"]
            .as_text()
            .expect("withdrawal token");
        assert_eq!(
            project
                .save_reviewed_profile_withdrawal("7", token)
                .expect_err("older project")
                .code,
            "project_changed"
        );
        assert_eq!(
            project
                .save_reviewed_profile_observation("8", token)
                .expect_err("withdrawal review cannot save an observation")
                .code,
            "profile_review_stale"
        );
        assert_eq!(
            project
                .save_reviewed_profile_withdrawal("8", "older-token")
                .expect_err("older review")
                .code,
            "profile_review_stale"
        );
        let with_event = |event| {
            let mut fields = current.as_object().expect("current ledger").clone();
            let Some(Value::List(events)) = fields.get_mut("events") else {
                panic!("current events");
            };
            events.push(event);
            Value::Object(fields).to_text()
        };
        let concurrent = with_event(
            parse(&format!(r#"{{"observation":{parallel}}}"#)).expect("concurrent event"),
        );
        fs::write(&ledger_path, &concurrent).expect("simulate a newer ledger save");
        let trace = project.api.call("trace", &Value::Null).expect("trace");
        assert_eq!(
            project
                .save_reviewed_profile_withdrawal("8", token)
                .expect_err("newer disk ledger")
                .code,
            "stale_project"
        );
        assert_eq!(
            project.api.call("trace", &Value::Null).expect("trace"),
            trace
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).expect("newer ledger"),
            concurrent
        );
        fs::write(&ledger_path, current.to_text()).expect("restore verified test fixture");
        assert_eq!(
            project
                .save_reviewed_profile_withdrawal("8", token)
                .expect("save the reviewed withdrawal"),
            "profiles/evidence.json"
        );
        assert_eq!(
            project
                .save_reviewed_profile_withdrawal("8", token)
                .expect_err("review was consumed")
                .code,
            "profile_review_stale"
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).expect("saved withdrawal"),
            with_event(request)
        );
        assert_eq!(
            fs::read(&prior_path).expect("original edition"),
            prior_bytes
        );
        let (_, mut api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("reopen the withdrawal");
        let reopened = api
            .call("list_profile_evidence", &pin)
            .expect("read history");
        let rows = reopened.as_object().expect("evidence report")["observations"]
            .as_list()
            .expect("observation rows");
        assert_eq!(rows.len(), 2);
        let original = rows[0].as_object().expect("original evidence row");
        assert_eq!(original["status"].as_text(), Some("revoked"));
        assert_eq!(
            original["observation"],
            parse(observation).expect("original evidence")
        );
        let edition = api
            .call("read_profile_edition", &read)
            .expect("read cited edition");
        assert_eq!(
            edition.as_object().expect("edition reply")["profile"],
            expected
        );
    }

    #[test]
    fn profile_edition_save_uses_the_open_project_and_rolls_back_a_refusal() {
        let (fixture, _) = project_fixture("profile-save", false);
        assert!(!fixture.path.join("draft.json").exists());
        let (_, api) = open_saved_project(&fixture.root, &fixture.relative)
            .expect("open the undrafted project");
        let mut project = OpenProject {
            session: 8,
            view: None,
            api,
            reviewed_change: None,
        };
        let args = Value::Object(BTreeMap::new());
        let answers = r#"{"profile_id":"cutting-room","content_version":"1.0.0","vendor":"Example","product":"CAD","receiver_version":"13.x","answers":{"units":"mm","dxf_version_target":"r13","cut_sew_swap":null,"seam_allowance_policy":"excluded"}}"#;
        let preview = |answers: &str| {
            sc_cli::profile_setup::preview(&parse(answers).expect("answers"))
                .expect("reviewed edition")
                .to_value()
        };
        let mut first = preview(answers);
        let Value::Object(fields) = &mut first else {
            panic!("edition fields");
        };
        let Some(Value::List(parameters)) = fields.get_mut("parameters") else {
            panic!("edition parameters");
        };
        parameters.push(
            parse(r#"{"name":"max_cutting_width_mm","type":"f32","state":"known","value":9007199254740993}"#)
                .expect("exact width"),
        );
        let Some(Value::List(rules)) = fields.get_mut("constraints_ast") else {
            panic!("edition rules");
        };
        let wide_rule = parse(r#"{"ast_version":1,"id":"wide-rule","scope":"profile","status":"hard","provenance":["Exact test value"],"template":[{"label":"max_cutting_width_mm"},{"text":" has a receiver limit."}],"condition":{"op":"compare","relation":"le","left":{"terms":[{"parameter":"max_cutting_width_mm","coefficient":"1/3"}],"constant":0,"unit":"mm"},"right":{"terms":[],"constant":9007199254740993,"unit":"mm"}}}"#)
            .expect("exact wide rule");
        rules.push(wide_rule.clone());
        let changed = answers.replace("\"mm\"", "\"cm\"");
        let second = preview(&changed.replace("\"1.0.0\"", "\"1.1.0\""));
        let first_path = "profiles/cutting-room/1.0.0.json";
        let second_path = "profiles/cutting-room/1.1.0.json";
        assert_eq!(
            project
                .save_profile_edition("7", first.clone())
                .expect_err("a preview from an earlier open must refuse")
                .code,
            "project_changed"
        );
        assert!(!fixture.path.join("profiles").exists());
        assert_eq!(
            project
                .save_profile_edition("8", first.clone())
                .expect("save the reviewed edition without drafting"),
            first_path
        );
        assert_eq!(
            project
                .save_profile_edition("8", preview(&changed))
                .expect_err("different answers need a higher version")
                .code,
            "profile_change_without_version"
        );
        assert_eq!(
            fs::read_to_string(fixture.path.join(first_path)).expect("first edition"),
            first.to_text()
        );

        let inputs = fixture.path.join("inputs.json");
        let original = fs::read_to_string(&inputs).expect("saved inputs");
        let newer = format!("{original}\n");
        fs::write(&inputs, &newer).expect("simulate a later disk edit");
        let recording = project.api.recording();
        let trace = project.api.call("trace", &args).expect("before trace");
        assert_eq!(
            project
                .save_profile_edition("8", second.clone())
                .expect_err("a stale save must refuse the edition")
                .code,
            "stale_project"
        );
        assert_eq!(project.api.recording(), recording);
        assert_eq!(
            project.api.call("trace", &args).expect("after trace"),
            trace
        );
        assert_eq!(fs::read_to_string(&inputs).expect("newer inputs"), newer);
        fs::write(&inputs, original).expect("restore the fixture");
        project.api.call("save_project", &args).expect("later save");
        assert!(!fixture.path.join(second_path).exists());
        assert_eq!(
            project
                .save_profile_edition("8", second.clone())
                .expect("save changed answers in the next edition"),
            second_path
        );
        let (_, api) =
            open_saved_project(&fixture.root, &fixture.relative).expect("reopen both editions");
        let mut reopened = OpenProject {
            session: 9,
            view: None,
            api,
            reviewed_change: None,
        };
        let recorded = reopened.api.recording();
        let trace = reopened.api.call("trace", &args).expect("before reading");
        assert_eq!(
            reopened
                .list_profile_editions("8")
                .expect_err("stale list")
                .code,
            "project_changed"
        );
        assert_eq!(
            reopened
                .read_profile_edition("8", "cutting-room".to_owned(), "1.0.0".to_owned())
                .expect_err("stale selection")
                .code,
            "project_changed"
        );
        let list = reopened
            .list_profile_editions("9")
            .expect("checked editions");
        let rows = list.as_object().expect("inventory fields")["editions"]
            .as_list()
            .expect("editions");
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].as_object().expect("edition")["path"].as_text(),
            Some(first_path)
        );
        let saved = reopened
            .read_profile_edition("9", "cutting-room".to_owned(), "1.0.0".to_owned())
            .expect("read exact edition");
        let parameters = saved.as_object().expect("edition fields")["parameters"]
            .as_list()
            .expect("parameters");
        assert_eq!(
            parameters
                .last()
                .expect("width parameter")
                .as_object()
                .expect("width fields")["value"]
                .as_text(),
            Some("9007199254740993")
        );
        let change = r#"{"profile_id":"cutting-room","content_version":"1.0.0","next_content_version":"1.2.0","parameter":{"name":"max_cutting_width_mm","type":"f32","state":"known","value":"9007199254740995"}}"#;
        assert_eq!(
            reopened
                .preview_profile_parameter("8", change)
                .expect_err("stale parameter editor")
                .code,
            "project_changed"
        );
        let proposal = reopened
            .preview_profile_parameter("9", change)
            .expect("preview without a drawing");
        let proposal = proposal.as_object().expect("preview fields");
        let width = proposal["profile"].as_object().expect("profile fields")["parameters"]
            .as_list()
            .expect("parameters")
            .last()
            .expect("width parameter");
        assert_eq!(
            width.as_object().expect("width fields")["value"].as_text(),
            Some("9007199254740995")
        );
        assert_eq!(
            proposal["constraint_checks"]
                .as_list()
                .expect("checks")
                .len(),
            1
        );
        assert!(!fixture
            .path
            .join("profiles/cutting-room/1.2.0.json")
            .exists());
        assert_eq!(reopened.api.recording(), recorded);
        assert_eq!(
            reopened
                .api
                .call("trace", &args)
                .expect("after reading and preview"),
            trace
        );
        let token = proposal["review"].as_text().expect("review token");
        assert!(reopened
            .preview_profile_parameter("9", "malformed change")
            .is_err());
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", token)
                .expect_err("failed preview clears the review")
                .code,
            "profile_review_stale"
        );
        let current = reopened
            .preview_profile_parameter("9", change)
            .expect("review exact width again");
        let token = current.as_object().expect("preview")["review"]
            .as_text()
            .expect("review token");
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("8", token)
                .expect_err("an earlier session cannot save this review")
                .code,
            "project_changed"
        );
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", "wrong-token")
                .expect_err("an unknown review cannot be saved")
                .code,
            "profile_review_stale"
        );
        let on_disk = fs::read(&inputs).expect("inputs before the reviewed save");
        fs::write(&inputs, newer).expect("make the reviewed save stale");
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", token)
                .expect_err("stale project refuses the reviewed save")
                .code,
            "stale_project"
        );
        assert_eq!(reopened.api.recording(), recorded);
        assert_eq!(
            reopened
                .api
                .call("trace", &args)
                .expect("trace after refused save"),
            trace
        );
        fs::write(&inputs, on_disk).expect("restore inputs");
        reopened
            .api
            .call("save_project", &args)
            .expect("save after rollback");
        let third_path = "profiles/cutting-room/1.2.0.json";
        assert!(!fixture.path.join(third_path).exists());
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", token)
                .expect("retry reviewed save"),
            third_path
        );
        let third =
            fs::read_to_string(fixture.path.join(third_path)).expect("saved reviewed edition");
        assert_eq!(sc_store::sha256_hex(third.as_bytes()), token);
        assert!(third.contains("\"value\": 9007199254740995"));
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", token)
                .expect_err("saved review is consumed")
                .code,
            "profile_review_stale"
        );
        let pens = r#"{"profile_id":"cutting-room","content_version":"1.2.0","next_content_version":"1.3.0","parameter":{"name":"hpgl_pens","type":"pen_map","state":"known","value":{"cut":"9007199254740993","draw":"4"}}}"#;
        let invalid = pens.replace("9007199254740993", "9223372036854775808");
        assert!(reopened.preview_profile_parameter("9", &invalid).is_err());
        let pen_path = "profiles/cutting-room/1.3.0.json";
        let reviewed = reopened
            .preview_profile_parameter("9", pens)
            .expect("review exact pen numbers");
        assert!(!fixture.path.join(pen_path).exists());
        let pen_token = reviewed.as_object().expect("preview")["review"]
            .as_text()
            .expect("review token");
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", pen_token)
                .expect("save exact pen numbers"),
            pen_path
        );
        let stored_pens =
            fs::read_to_string(fixture.path.join(pen_path)).expect("saved pen edition");
        assert_eq!(sc_store::sha256_hex(stored_pens.as_bytes()), pen_token);
        assert!(stored_pens.contains("\"cut\": 9007199254740993"));
        assert!(stored_pens.contains("\"draw\": 4"));
        let targets = r#"{"profile_id":"cutting-room","content_version":"1.3.0","next_content_version":"1.4.0","accepts":["dxf-aama-named","plt"]}"#;
        let reviewed = reopened
            .preview_profile_targets("9", targets)
            .expect("review accepted targets");
        let target_token = reviewed.as_object().expect("preview")["review"]
            .as_text()
            .expect("review token");
        let invalid = targets.replace("\"dxf-aama-named\",", "");
        assert_eq!(
            reopened
                .preview_profile_targets("9", &invalid)
                .expect_err("the named DXF rule must retain a target")
                .code,
            "profile_constraint_scope"
        );
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", target_token)
                .expect_err("invalidated review must refuse")
                .code,
            "profile_review_stale"
        );
        let target_path = "profiles/cutting-room/1.4.0.json";
        assert!(!fixture.path.join(target_path).exists());
        reopened
            .preview_profile_targets("9", targets)
            .expect("refresh target review");
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", target_token)
                .expect("save accepted targets"),
            target_path
        );
        let stored_targets =
            fs::read_to_string(fixture.path.join(target_path)).expect("saved target edition");
        assert_eq!(
            sc_store::sha256_hex(stored_targets.as_bytes()),
            target_token
        );
        assert_eq!(
            fs::read_to_string(fixture.path.join(pen_path)).expect("prior pen edition"),
            stored_pens
        );
        let rules = r#"{"profile_id":"cutting-room","content_version":"1.4.0","next_content_version":"1.5.0","rule_ids":["wide-rule","factory-drawing-units"]}"#;
        let reviewed = reopened
            .preview_profile_rules("9", rules)
            .expect("preview retained rules");
        assert_eq!(
            reopened
                .preview_profile_rules("8", rules)
                .expect_err("stale rule editor")
                .code,
            "project_changed"
        );
        let rule_token = reviewed.as_object().expect("preview")["review"]
            .as_text()
            .expect("rule token");
        let rule_path = "profiles/cutting-room/1.5.0.json";
        assert!(!fixture.path.join(rule_path).exists());
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", rule_token)
                .expect("save retained rules"),
            rule_path
        );
        let stored_rules = fs::read_to_string(fixture.path.join(rule_path)).expect("saved rules");
        assert_eq!(sc_store::sha256_hex(stored_rules.as_bytes()), rule_token);
        let canonical = parse(&stored_rules).expect("canonical rule edition");
        let canonical = canonical.as_object().expect("canonical fields");
        let retained = canonical["constraints_ast"]
            .as_list()
            .expect("retained rules");
        assert_eq!(retained.len(), 2);
        assert_eq!(retained[0], wide_rule);
        assert!(!canonical.contains_key("rule_explanations"));
        let display = reopened
            .read_profile_edition("9", "cutting-room".to_owned(), "1.5.0".to_owned())
            .expect("reopen retained rules");
        assert_eq!(
            display.as_object().expect("display fields")["rule_explanations"]
                .as_object()
                .expect("rule explanations")["wide-rule"]
                .as_text(),
            Some("maximum cutting width has a receiver limit.")
        );
        assert_eq!(
            fs::read_to_string(fixture.path.join(target_path)).expect("prior target edition"),
            stored_targets
        );
        let requirement = r#"{"profile_id":"cutting-room","content_version":"1.5.0","next_content_version":"1.6.0","requirement":{"id":"keep-cut-line","parameter":"cut_sew_swap","value":false,"source":"Confirmed construction notes","artifact":"dxf-aama-named"}}"#;
        let preview = reopened
            .preview_profile_rules("9", requirement)
            .expect("preview a new choice rule");
        let preview = preview.as_object().expect("choice preview");
        let choice_token = preview["review"].as_text().expect("choice token");
        assert_eq!(
            preview["rule_explanations"]
                .as_object()
                .expect("rule explanations")["keep-cut-line"]
                .as_text(),
            Some("The required choice for Line on the cut layer is The cut boundary.")
        );
        let choice_path = "profiles/cutting-room/1.6.0.json";
        assert!(!fixture.path.join(choice_path).exists());
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", choice_token)
                .expect("save choice rule"),
            choice_path
        );
        let stored_choice =
            fs::read_to_string(fixture.path.join(choice_path)).expect("choice edition");
        assert_eq!(sc_store::sha256_hex(stored_choice.as_bytes()), choice_token);
        let stored_choice = parse(&stored_choice).expect("canonical choice edition");
        let changed_rules = stored_choice.as_object().expect("choice fields")["constraints_ast"]
            .as_list()
            .expect("new rule list");
        assert_eq!(&changed_rules[..retained.len()], retained);
        assert_eq!(
            changed_rules.last().expect("appended rule"),
            &parse(r#"{"ast_version":1,"id":"keep-cut-line","scope":{"artifact":"dxf-aama-named"},"status":"hard","provenance":["Confirmed construction notes"],"template":[{"text":"The required choice for Line on the cut layer is The cut boundary."}],"condition":{"op":"is","parameter":"cut_sew_swap","value":false}}"#)
                .expect("exact scoped Boolean rule")
        );
        let length = r#"{"profile_id":"cutting-room","content_version":"1.6.0","next_content_version":"1.7.0","requirement":{"id":"receiver-width","parameter":"max_cutting_width_mm","value":"9007199254740995","relation":"at_most","source":"Receiver table"}}"#;
        let reviewed = reopened
            .preview_profile_rules("9", length)
            .expect("preview an exact width limit");
        let reviewed = reviewed.as_object().expect("width review");
        let width_token = reviewed["review"].as_text().expect("width token");
        assert_eq!(
            reviewed["constraint_checks"]
                .as_list()
                .expect("width checks")[0]
                .as_object()
                .expect("width check")["outcome"]
                .as_text(),
            Some("satisfied")
        );
        let bound_path = "profiles/cutting-room/1.7.0.json";
        assert!(!fixture.path.join(bound_path).exists());
        assert_eq!(
            reopened
                .save_reviewed_profile_parameter("9", width_token)
                .expect("save exact width limit"),
            bound_path
        );
        let stored_limit = fs::read_to_string(fixture.path.join(bound_path)).expect("saved limit");
        assert_eq!(sc_store::sha256_hex(stored_limit.as_bytes()), width_token);
        assert!(stored_limit.contains("\"constant\": 9007199254740995"));
        let limit_profile = parse(&stored_limit).expect("canonical length edition");
        let limit_rules = limit_profile.as_object().expect("length fields")["constraints_ast"]
            .as_list()
            .expect("length rules");
        assert_eq!(&limit_rules[..changed_rules.len()], changed_rules);
        for (profile, path) in [(first, first_path), (second, second_path)] {
            assert_eq!(
                fs::read_to_string(fixture.path.join(path)).expect("canonical edition"),
                profile.to_text()
            );
            assert_eq!(
                reopened
                    .save_profile_edition("9", profile)
                    .expect("retry same bytes"),
                path
            );
        }
    }
}

#[cfg(target_os = "macos")]
fn input_bounds(size: PhysicalSize<u32>, chrome_height: u32) -> Rect {
    Rect {
        position: PhysicalPosition::new(0.0, f64::from(chrome_height)).into(),
        size: PhysicalSize::new(size.width, size.height.saturating_sub(chrome_height)).into(),
    }
}

fn chrome_size(size: PhysicalSize<u32>, scale: f64, panel_open: bool) -> PhysicalSize<u32> {
    let toolbar = LogicalSize::new(0.0, CHROME_HEIGHT).to_physical::<u32>(scale);
    let height = if panel_open {
        toolbar.height.max((f64::from(size.height) * 0.6).round() as u32)
    } else {
        toolbar.height
    };
    PhysicalSize::new(size.width, height.min(size.height))
}

fn chrome_webview_size(window: PhysicalSize<u32>, toolbar: PhysicalSize<u32>) -> PhysicalSize<u32> {
    if cfg!(target_os = "linux") {
        window
    } else {
        toolbar
    }
}

struct WindowLayout {
    window: Window,
    chrome: Webview,
    panel_open: AtomicBool,
    #[cfg(target_os = "linux")]
    gtk_input: gtk::glib::SendWeakRef<gtk::EventBox>,
    #[cfg(target_os = "macos")]
    input: Option<Webview>,
}

impl WindowLayout {
    fn resize(&self, size: PhysicalSize<u32>, scale: f64, open: bool) -> tauri::Result<()> {
        let controls = chrome_size(size, scale, open);
        self.chrome.set_size(chrome_webview_size(size, controls))?;
        #[cfg(target_os = "macos")]
        if let Some(input) = &self.input {
            input.set_bounds(input_bounds(size, controls.height))?;
        }
        #[cfg(target_os = "linux")]
        gtk_viewport::resize_chrome(&self.chrome, &self.gtk_input, controls.height, scale)?;
        Ok(())
    }

    fn redraw(&self, renderer: &Mutex<Option<Renderer>>, size: PhysicalSize<u32>, scale: f64) {
        redraw(
            renderer,
            size,
            chrome_size(size, scale, self.panel_open.load(Ordering::Relaxed)).height,
            scale,
            #[cfg(target_os = "macos")]
            self.input.as_ref(),
        );
    }
}

pub(super) fn set_panel_open(app: &AppHandle, open: bool) -> Result<(), ProjectError> {
    let canvas = app.state::<Canvas>();
    let layout = &canvas.layout;
    let resize = || -> tauri::Result<()> {
        let size = layout.window.inner_size()?;
        let scale = layout.window.scale_factor()?;
        layout.resize(size, scale, open)?;
        layout.panel_open.store(open, Ordering::Relaxed);
        layout.redraw(&canvas.renderer, size, scale);
        Ok(())
    };
    resize().map_err(|error| ProjectError::new("viewport", error.to_string()))
}

pub(super) fn attach(app: &mut App, runtime: PathBuf) -> Result<(), Box<dyn Error>> {
    let window = tauri::Window::builder(app, "main")
        .title("StitchCAD")
        .inner_size(1080.0, 740.0)
        .min_inner_size(640.0, 460.0)
        .build()?;
    let size = window.inner_size()?;
    let scale = window.scale_factor()?;
    let toolbar = chrome_size(size, scale, false);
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
        scale,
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
    let layout = Arc::new(WindowLayout {
        window: window.clone(),
        chrome,
        panel_open: AtomicBool::new(false),
        #[cfg(target_os = "linux")]
        gtk_input: gtk_viewport::attach_input(&overlay, Arc::clone(&renderer)),
        #[cfg(target_os = "macos")]
        input: input.clone(),
    });
    app.manage(Canvas {
        renderer: Arc::clone(&renderer),
        graphics_error,
        opening: async_runtime::Mutex::new(()),
        open_project: Arc::new(Mutex::new(None)),
        layout: Arc::clone(&layout),
    });
    let resize_renderer = Arc::clone(&renderer);
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Focused(true)) {
            if let (Ok(size), Ok(scale)) =
                (layout.window.inner_size(), layout.window.scale_factor())
            {
                layout.redraw(&resize_renderer, size, scale);
            }
            return;
        }
        let (size, scale) = match event {
            WindowEvent::Resized(size) => match layout.window.scale_factor() {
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
        if let Err(error) = layout.resize(size, scale, layout.panel_open.load(Ordering::Relaxed)) {
            eprintln!("StitchCAD controls resize: {error}");
            return;
        }
        layout.redraw(&resize_renderer, size, scale);
    });
    if let Err(error) = window.set_focus() {
        eprintln!("StitchCAD viewport focus: {error}");
    }
    redraw(
        &renderer,
        size,
        height,
        scale,
        #[cfg(target_os = "macos")]
        None,
    );
    Ok(())
}

fn redraw(
    renderer: &Mutex<Option<Renderer>>,
    size: PhysicalSize<u32>,
    chrome_height: u32,
    scale: f64,
    #[cfg(target_os = "macos")] input: Option<&Webview>,
) {
    if let Ok(mut renderer) = renderer.lock() {
        if let Some(renderer) = renderer.as_mut() {
            if let Err(error) = renderer.resize(size, chrome_height, scale) {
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

fn inspected_draft(api: &mut Api, revision: &str) -> Option<AuthoredDraft> {
    let args = Value::Object(BTreeMap::new());
    let response = api.call("inspect_draft_pieces", &args).ok()?;
    let record = response.as_object()?;
    if record.get("revision")?.as_text()? != revision {
        return None;
    }
    let result = record.get("result")?;
    let mut draft: AuthoredDraft = serde_json::from_str(&result.to_text()).ok()?;
    if let Some(model) = draft
        .published_model
        .take()
        .filter(|model| model.state == "known")
    {
        let mut copies = BTreeMap::<_, Vec<_>>::new();
        for copy in model.copies {
            copies.entry(copy.piece_id.clone()).or_default().push(copy);
        }
        for piece in &mut draft.pieces {
            if let Some(id) = &piece.id {
                piece.cut_copies = copies.remove(id).unwrap_or_default();
            }
        }
    }
    Some(draft)
}

fn unavailable_drawing(api: &mut Api, revision: &str, message: String) -> DrawingStatus {
    DrawingStatus::Unavailable {
        message,
        authored: inspected_draft(api, revision),
    }
}

pub(super) async fn open(
    app: AppHandle,
    root: PathBuf,
    path: String,
) -> Result<ProjectSummary, ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    let session = {
        let opened = canvas
            .open_project
            .lock()
            .map_err(|error| ProjectError::new("project_load", error.to_string()))?;
        opened
            .as_ref()
            .map_or(0, |previous| previous.session)
            .checked_add(1)
            .ok_or_else(|| {
                ProjectError::new("project_load", "The project session limit was reached.")
            })?
    };
    let graphics_error = canvas.graphics_error.clone();
    let (mut summary, mut api, drawing) = async_runtime::spawn_blocking(move || {
        let (mut summary, mut api) = open_saved_project(&root, &path)?;
        if let Some(message) = graphics_error {
            summary.drawing = Some(unavailable_drawing(&mut api, &summary.revision, message));
            return Ok((summary, api, None));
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
                let mut copies = inspected_draft(&mut api, &summary.revision)
                    .map(|draft| {
                        draft
                            .pieces
                            .into_iter()
                            .map(|piece| (piece.name, piece.cut_copies))
                            .collect::<BTreeMap<_, _>>()
                    })
                    .unwrap_or_default();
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
                        cut_copies: copies.remove(&piece.name).unwrap_or_default(),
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
                ))
            });
        Ok::<_, ProjectError>((summary, api, Some(drawing)))
    })
    .await
    .map_err(|error| ProjectError::new("project_load", error.to_string()))??;

    let view = if let Some(drawing) = drawing {
        let (scene, details) = match drawing {
            Ok((scene, details)) => (Some(scene), Ok(details)),
            Err(message) => (None, Err(message)),
        };
        let piece_count = scene.as_ref().map_or(0, |scene| scene.pieces.len());
        let number = apply_view(&app, &canvas, move |renderer| renderer.show(scene)).await?;
        let view = number.to_string();
        #[cfg(target_os = "macos")]
        if let Some(input) = &canvas.layout.input {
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
        match details {
            Ok(details) => {
                summary.drawing = Some(DrawingStatus::Ready {
                    piece_count,
                    view: view.clone(),
                    details,
                });
                Some(view)
            }
            Err(message) => {
                summary.drawing = Some(unavailable_drawing(&mut api, &summary.revision, message));
                None
            }
        }
    } else {
        None
    };
    *canvas
        .open_project
        .lock()
        .map_err(|error| ProjectError::new("project_load", error.to_string()))? =
        Some(OpenProject {
            session,
            view,
            api,
            reviewed_change: None,
        });
    summary.session = Some(session.to_string());
    Ok(summary)
}

pub(super) async fn grading_report(
    app: AppHandle,
    view: String,
    path: GradingPath,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(drawing_unavailable)?
            .grade(&view, path)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn export_graded(
    app: AppHandle,
    view: String,
    mode: String,
) -> Result<Vec<String>, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(drawing_unavailable)?
            .export_graded(&view, &mode)
    })
    .await
}

pub(super) async fn export_profile_draft(
    app: AppHandle,
    session: String,
    view: String,
    request: DraftExportRequest,
) -> Result<Vec<String>, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(|| {
                ProjectError::new(
                    "project_unavailable",
                    "Open a drafted project before exporting.",
                )
            })?
            .export_profile_draft(&session, &view, &request)
    })
    .await
}

pub(super) async fn check_profile_production(
    app: AppHandle,
    session: String,
    view: String,
    request: DraftExportRequest,
    preview_manifest: bool,
    started: tauri::ipc::Channel<String>,
) -> Result<String, ProjectError> {
    let checks = app.state::<production_check::Checks>();
    let active = checks.begin()?;
    started
        .send(active.id().to_owned())
        .map_err(|error| ProjectError::new("production_check_worker", error.to_string()))?;
    let input = with_open_project(app.clone(), move |opened| {
        opened
            .ok_or_else(|| {
                ProjectError::new(
                    "project_unavailable",
                    "Open a drafted project before checking production inputs.",
                )
            })?
            .production_check_input(&session, &view, &request, preview_manifest)
    })
    .await?;
    let worker = active.worker();
    async_runtime::spawn_blocking(move || worker.run(&input))
        .await
        .map_err(|error| ProjectError::new("production_check_worker", error.to_string()))?
}

pub(super) async fn prepare_release_candidate(
    app: AppHandle,
    session: String,
    view: String,
    request: ReleaseCandidateRequest,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(|| {
                ProjectError::new(
                    "project_unavailable",
                    "Open a drafted project before preparing a release candidate.",
                )
            })?
            .prepare_release_candidate(&session, &view, &request)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn preview_quote_pack(
    app: AppHandle,
    session: String,
    view: String,
    request: Option<String>,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(|| {
                ProjectError::new(
                    "project_unavailable",
                    "Open a drafted project before previewing a quote pack.",
                )
            })?
            .preview_quote_pack(&session, &view, request.as_deref())
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn save_quote_pack(
    app: AppHandle,
    session: String,
    view: String,
    request: Option<String>,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(|| {
                ProjectError::new(
                    "project_unavailable",
                    "Open a drafted project before saving a quote pack.",
                )
            })?
            .save_quote_pack(&session, &view, request.as_deref())
            .map(|report| report.to_text())
    })
    .await
}

fn drawing_unavailable() -> ProjectError {
    ProjectError::new(
        "drawing_unavailable",
        "Open a drafted project before grading.",
    )
}

pub(super) async fn save_profile_edition(
    app: AppHandle,
    session: String,
    profile: Value,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(|| {
                ProjectError::new(
                    "project_unavailable",
                    "Open a saved project before saving a Factory Profile.",
                )
            })?
            .save_profile_edition(&session, profile)
    })
    .await
}

fn profile_project_unavailable() -> ProjectError {
    ProjectError::new(
        "project_unavailable",
        "Open a saved project before viewing its Factory Profile editions.",
    )
}

pub(super) async fn list_profile_editions(
    app: AppHandle,
    session: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .list_profile_editions(&session)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn read_profile_edition(
    app: AppHandle,
    session: String,
    profile_id: String,
    version: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .read_profile_edition(&session, profile_id, version)
            .map(|profile| profile.to_text())
    })
    .await
}

pub(super) async fn inspect_profile_uncertainty(
    app: AppHandle,
    session: String,
    profile_id: String,
    version: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .inspect_profile_uncertainty(&session, profile_id, version)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn inspect_profile_format_policy(
    app: AppHandle,
    session: String,
    profile_id: String,
    version: String,
    target: String,
    stage: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .inspect_profile_format_policy(&session, profile_id, version, target, stage)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn list_profile_evidence(
    app: AppHandle,
    session: String,
    profile_id: String,
    version: String,
    parameter: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .list_profile_evidence(&session, profile_id, version, parameter)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn preview_profile_citations(
    app: AppHandle,
    session: String,
    change: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .preview_profile_citations(&session, &change)
            .map(|review| review.to_text())
    })
    .await
}

pub(super) async fn preview_profile_observation(
    app: AppHandle,
    session: String,
    draft: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .preview_profile_observation(&session, &draft)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn preview_profile_withdrawal(
    app: AppHandle,
    session: String,
    draft: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .preview_profile_withdrawal(&session, &draft)
            .map(|report| report.to_text())
    })
    .await
}

pub(super) async fn save_reviewed_profile_withdrawal(
    app: AppHandle,
    session: String,
    token: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .save_reviewed_profile_withdrawal(&session, &token)
    })
    .await
}

pub(super) async fn save_reviewed_profile_observation(
    app: AppHandle,
    session: String,
    token: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .save_reviewed_profile_observation(&session, &token)
    })
    .await
}

pub(super) async fn preview_profile_parameter(
    app: AppHandle,
    session: String,
    change: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .preview_profile_parameter(&session, &change)
            .map(|preview| preview.to_text())
    })
    .await
}

pub(super) async fn preview_profile_targets(
    app: AppHandle,
    session: String,
    change: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .preview_profile_targets(&session, &change)
            .map(|preview| preview.to_text())
    })
    .await
}

pub(super) async fn preview_profile_rules(
    app: AppHandle,
    session: String,
    change: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .preview_profile_rules(&session, &change)
            .map(|preview| preview.to_text())
    })
    .await
}

pub(super) async fn save_reviewed_profile_parameter(
    app: AppHandle,
    session: String,
    token: String,
) -> Result<String, ProjectError> {
    with_open_project(app, move |opened| {
        opened
            .ok_or_else(profile_project_unavailable)?
            .save_reviewed_profile_parameter(&session, &token)
    })
    .await
}

async fn with_open_project<T: Send + 'static>(
    app: AppHandle,
    operation: impl FnOnce(Option<&mut OpenProject>) -> Result<T, ProjectError> + Send + 'static,
) -> Result<T, ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    let open_project = Arc::clone(&canvas.open_project);
    async_runtime::spawn_blocking(move || {
        let mut opened = open_project
            .lock()
            .map_err(|error| ProjectError::new("project_session", error.to_string()))?;
        operation(opened.as_mut())
    })
    .await
    .map_err(|error| ProjectError::new("project_session", error.to_string()))?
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
    if let Some(input) = &canvas.layout.input {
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
    let input = canvas.layout.input.clone();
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
