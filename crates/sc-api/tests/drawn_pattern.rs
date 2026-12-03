//! The native view borrows the same current geometry as a command-line replay.

#![allow(clippy::expect_used)]

use sc_api::Api;
use sc_cli::{replay, Caller, CommandAuthority};
use sc_store::{parse, DirectoryRepository, FilePath, Repository, Value};
use std::{collections::BTreeMap, fs, path::PathBuf};

#[test]
fn saved_draft_can_be_inspected_without_changing_the_project() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("sc-api-drawn-pattern-{}", std::process::id()));
    fs::create_dir(&path).expect("create a local test project");
    let mut store = DirectoryRepository::new(&path).expect("open the test repository");
    let session = parse(include_str!(
        "../../../conformance/reference-skirt/session.json"
    ))
    .expect("parse the reference skirt session");
    replay(&session, &mut store).expect("replay and save the skirt");
    let snapshot = |store: &DirectoryRepository| -> BTreeMap<_, _> {
        store
            .list()
            .expect("list saved project files")
            .into_iter()
            .map(|file| {
                let bytes = store.read(&file).expect("read saved bytes");
                (file, bytes)
            })
            .collect()
    };
    let before = snapshot(&store);
    let exported_path =
        FilePath::new("exports/reference-skirt.canonical.json").expect("valid path");
    let exported = store
        .read(&exported_path)
        .expect("read the canonical reference drawing")
        .expect("the replay saved a reference drawing");
    let caller = Caller {
        agent: false,
        authorities: vec![CommandAuthority::Inspect, CommandAuthority::Generate],
    };
    let mut api = Api::new(caller, &path, None).expect("start API");
    let empty = Value::Object(BTreeMap::new());
    assert_eq!(
        api.drawn_pattern().expect_err("no open design").code,
        "no_design"
    );
    api.call("open_project", &empty)
        .expect("load the saved project");
    assert_eq!(
        api.drawn_pattern().expect_err("no drawing yet").code,
        "no_drawing"
    );
    api.call("draft_pattern", &empty)
        .expect("draw the saved project");
    let drawn = api.drawn_pattern().expect("inspect the drawn pattern");
    assert_eq!(drawn.revision, "0");
    assert_eq!(drawn.pieces.len(), 5);
    assert_eq!(sc_artifacts::to_canonical_text(drawn).as_bytes(), exported);
    assert_eq!(snapshot(&store), before);

    let caller = Caller {
        agent: true,
        authorities: Vec::new(),
    };
    let denied = Api::new(caller, &path, None).expect("start unprivileged API");
    assert_eq!(
        denied
            .drawn_pattern()
            .expect_err("inspect grant required")
            .code,
        "unauthorized"
    );
    fs::remove_dir_all(path).expect("remove our test project");
}
