//! The guided profile editor through the native command and a subsequent profile export.
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use sc_cli::{replay, saved_session_opening, Running};
use sc_profiles::{Effect, ParamValue, Profile, Resolve, State};
use sc_store::{parse, DirectoryRepository, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SKIRT: &str = include_str!("../../../conformance/reference-skirt/session.json");

fn project(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("profile-interview")
        .join(name);
    if path.exists() {
        std::fs::remove_dir_all(&path).expect("clears the last run");
    }
    let repository = DirectoryRepository::new(&path).expect("test repository");
    replay(&parse(SKIRT).expect("reference skirt"), repository).expect("save the sketch");
    path
}

fn interview(path: &Path, answers: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_stitchcad"))
        .arg("profile")
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("runs the guided CLI");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(answers.as_bytes())
        .expect("answers");
    child.wait_with_output().expect("command exits")
}

fn read_profile(directory: &Path, path: &str) -> Profile {
    let text = std::fs::read_to_string(directory.join(path)).expect("saved profile");
    Profile::from_value(&parse(&text).expect("canonical text")).expect("typed profile")
}

#[test]
fn plain_language_answers_save_rules_and_drive_a_named_dxf_draft() {
    let directory = project("known");
    let manifest = directory.join("project.json");
    let original = std::fs::read(&manifest).expect("saved design");
    let output = interview(
        &directory,
        "cutting-room\n1.0.0\nExample\nCAD\n13.x\n9\n1\n1\n1\n1\n1\n",
    );
    let transcript = String::from_utf8(output.stdout).expect("interview text");
    assert!(output.status.success(), "{transcript}");
    assert!(transcript.contains("Enter one of the numbers shown."));
    assert!(transcript.contains("Drawing units — Millimetres"));
    let path = "profiles/cutting-room/1.0.0.json";
    assert!(transcript.contains(path));
    for token in [
        "dxf_version_target",
        "cut_sew_swap",
        "seam_allowance_policy",
    ] {
        assert!(!transcript.contains(token));
    }
    assert_eq!(std::fs::read(&manifest).expect("saved design"), original);
    let profile = read_profile(&directory, path);
    assert_eq!(profile.rules.len(), 4);
    assert_eq!(
        profile.parameters[0].value,
        Some(ParamValue::Symbol("mm".to_owned()))
    );
    assert_eq!(
        profile.explain_rule("factory-drawing-units").as_deref(),
        Some("The factory chose “Millimetres” for Drawing units.")
    );

    let mut repository = DirectoryRepository::new(&directory).expect("test repository");
    let opening = saved_session_opening(&mut repository).expect("replay opening");
    let mut running = Running::open(&Value::Object(opening), repository).expect("start replay");
    for step in [
        r#"{"do":"reopen"}"#,
        r#"{"do":"draft"}"#,
        r#"{"do":"export_pattern","format":"profile_dxf_draft","path":"exports/interview.dxf",
            "factory_profile":{"path":"profiles/cutting-room/1.0.0.json","profile_id":"cutting-room",
                               "schema_version":"2.0","content_version":"1.0.0"}}"#,
        r#"{"do":"save"}"#,
    ] {
        running
            .step(&parse(step).expect("a step"))
            .expect("accepted replay step");
    }
    let dxf = std::fs::read_to_string(directory.join("exports/interview.dxf")).expect("draft file");
    assert!(dxf.contains("AC1009"));
    assert!(dxf.contains("UNAPPROVED"));
}

#[test]
fn the_interview_retains_unknowns_and_cancellation_saves_nothing() {
    let directory = project("unknown");
    let result = interview(
        &directory,
        "cutting-room\n1.0.0\nExample\nCAD\n13.2\n3\n4\n3\n3\n2\n",
    );
    assert!(result.status.success());
    assert!(!directory.join("profiles").exists());
    let result = interview(
        &directory,
        "cutting-room\n1.0.0\nExample\nCAD\n13.2\n3\n4\n3\n3\n1\n",
    );
    let transcript = String::from_utf8(result.stdout).expect("interview text");
    assert!(result.status.success(), "{transcript}");
    assert!(transcript.contains("Drawing units — I don’t know yet"));
    let profile = read_profile(&directory, "profiles/cutting-room/1.0.0.json");
    assert!(profile.rules.is_empty());
    assert_eq!(profile.parameters.len(), 4);
    for parameter in profile.parameters {
        assert_eq!(parameter.state, State::Unknown);
        assert!(parameter.value.is_none());
        assert!(parameter.default.is_none());
        assert_eq!(parameter.resolve, Some(Resolve::AskHuman));
        assert_eq!(parameter.artifact_effect, Some(Effect::BlocksRelease));
    }
}
