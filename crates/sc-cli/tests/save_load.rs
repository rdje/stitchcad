//! Native save and load preserve full semantics: the roadmap's §13 obligation, on the reference skirt, through the real program.
#![allow(clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
use sc_artifacts::{compare, from_canonical_text, Comparison};
use sc_cli::{replay, Caller, Running};
use sc_core::command::CommandAuthority;
use sc_core::ontology::EntityId;
use sc_store::{parse, sha256_hex, FilePath, MemoryRepository, ProjectStore, Repository, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "support/skirt_exports.rs"]
mod skirt_exports;
use skirt_exports::{CANONICAL_SHA256, DXF_SHA256};

const SKIRT: &str = include_str!("../../../conformance/reference-skirt/session.json");

// The skirt's own opening, with other steps. Its `draft` steps name nothing unless the test says so.
fn with_steps(steps: &str) -> Value {
    let mut session = parse(SKIRT).expect("valid");
    let Value::Object(fields) = &mut session else {
        panic!("an object")
    };
    fields.insert("steps".to_owned(), parse(steps).expect("valid steps"));
    session
}

fn first_save() -> MemoryRepository {
    let mut disk = MemoryRepository::new();
    replay(&parse(SKIRT).expect("valid"), &mut disk)
        .unwrap_or_else(|failure| panic!("{failure:?}"));
    disk
}

fn run(session: &Value, disk: &mut MemoryRepository) -> Vec<Value> {
    let transcript = replay(session, &mut *disk).unwrap_or_else(|failure| panic!("{failure:?}"));
    transcript.as_list().expect("a transcript").to_vec()
}

fn file(disk: &MemoryRepository, name: &str) -> String {
    let bytes = disk
        .read(&FilePath::new(name).expect("a path"))
        .expect("reads")
        .unwrap_or_else(|| panic!("no {name}"));
    String::from_utf8(bytes).expect("text")
}

fn saved_file(disk: &MemoryRepository, name: &str) -> String {
    // The store keeps a project's files under its own prefix, so a test asks by the path's end.
    let found: Vec<FilePath> = disk
        .list()
        .expect("lists")
        .into_iter()
        .filter(|path| path.as_str().ends_with(name))
        .collect();
    let [only] = found.as_slice() else {
        panic!("{name}: {found:?}")
    };
    file(disk, only.as_str())
}

fn result_of(record: &Value) -> Value {
    record.as_object().expect("a record")["result"].clone()
}

#[test]
fn inspect_only_caller_reads_the_reopened_draft_without_a_drawing() {
    let mut disk = first_save();
    let before = disk.image().clone();
    let session = with_steps("[]");
    let caller = Caller {
        agent: true,
        authorities: vec![CommandAuthority::Inspect],
    };
    let request = parse(r#"{"do":"inspect_draft_pieces"}"#).expect("inspection step");
    {
        let mut running = Running::open_as(&session, &mut disk, &caller).expect("opens");
        let unopened = running
            .step(&request)
            .expect_err("no authored draft")
            .to_value();
        assert_eq!(
            unopened.as_object().expect("diagnostic")["failed"].as_text(),
            Some("no_draft")
        );
        running
            .step(&parse(r#"{"do":"reopen"}"#).expect("reopen step"))
            .expect("reopens");
        let before_trace = running.trace();
        assert!(running.pattern().is_none());
        let record = running.step(&request).expect("inspects saved source");
        let result = result_of(&record);
        let fields = result.as_object().expect("piece report");
        assert_eq!(fields["style"].as_text(), Some("reference_skirt"));
        assert_eq!(fields["release_materials"], Value::Null);
        let pieces = fields["pieces"].as_list().expect("pieces");
        assert_eq!(pieces.len(), 5);
        let left = pieces
            .iter()
            .filter_map(Value::as_object)
            .find(|piece| piece["name"].as_text() == Some("skirt_back_left"))
            .expect("left back piece");
        assert_eq!(left["quantity"].as_int(), Some(1));
        assert_eq!(left["mirror_of"].as_text(), Some("skirt_back_right"));
        assert_eq!(left["cut_instructions"], Value::Null);
        assert!(running.pattern().is_none());
        assert_eq!(running.trace(), before_trace);
        assert_eq!(
            result_of(&running.step(&request).expect("reads again")),
            result
        );
    }
    assert_eq!(disk.image(), &before);
}

#[test]
fn saved_piece_ids_survive_edits_reordering_and_history() {
    let session = parse(SKIRT).expect("valid reference session");
    let steps = session.as_object().expect("session")["steps"]
        .as_list()
        .expect("steps");
    let authored = steps
        .iter()
        .find(|step| step.as_object().expect("step")["do"].as_text() == Some("draft"))
        .expect("authored draft step");
    let mut expanded = authored.as_object().expect("draft definition").clone();
    let Some(Value::List(pieces)) = expanded.get_mut("pieces") else {
        panic!("pieces in source order");
    };
    let mut spare = pieces
        .last()
        .expect("interfacing piece")
        .as_object()
        .expect("a piece")
        .clone();
    spare.insert(
        "name".to_owned(),
        Value::Text("spare_interfacing".to_owned()),
    );
    pieces.push(Value::Object(spare));
    pieces.swap(3, 4);
    let expanded = Value::Object(expanded);
    let named = |text| parse(text).expect("step");
    let inspect = named(r#"{"do":"inspect_draft_pieces"}"#);

    let mut disk = MemoryRepository::new();
    let inspect_ids = |running: &mut Running<&mut MemoryRepository>| {
        let report = result_of(&running.step(&inspect).expect("inspect draft"));
        report.as_object().expect("draft")["pieces"]
            .as_list()
            .expect("pieces")
            .iter()
            .map(|row| {
                let piece = row.as_object().expect("piece");
                let name = piece["name"].as_text().expect("name").to_owned();
                let id = piece
                    .get("id")
                    .and_then(Value::as_text)
                    .expect("issued piece identity");
                (name, id.parse::<EntityId>().expect("canonical identity"))
            })
            .collect::<BTreeMap<_, _>>()
    };
    let saved_ids = {
        let mut running = Running::open(&session, &mut disk).expect("open session");
        running.step(authored).expect("author first draft");
        let first = inspect_ids(&mut running);
        assert_eq!(first.len(), 5);
        assert_eq!(
            first
                .values()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            5
        );
        running.step(authored).expect("redraw identical source");
        assert_eq!(running.revision(), "0");
        assert_eq!(inspect_ids(&mut running), first);

        let before = running.project_snapshot().expect("snapshot");
        for field in [
            "piece_identities",
            "edge_declarations",
            "edge_edit_operations",
        ] {
            let mut forged = expanded.as_object().expect("expanded draft").clone();
            forged.insert(field.to_owned(), Value::Null);
            let refusal = running
                .step(&Value::Object(forged))
                .expect_err("caller identities are refused");
            assert!(refusal
                .to_value()
                .to_text()
                .contains(&format!("the session assigns {field}")));
        }
        assert!(running.project_snapshot().expect("same snapshot") == before);

        let mut invalid = expanded.as_object().expect("expanded draft").clone();
        let Some(Value::List(pieces)) = invalid.get_mut("pieces") else {
            panic!("expanded pieces");
        };
        let Some(Value::Object(spare)) = pieces.last_mut() else {
            panic!("spare piece");
        };
        spare.insert("edges".to_owned(), Value::List(Vec::new()));
        running
            .step(&Value::Object(invalid))
            .expect_err("invalid drawing is refused");
        assert!(running.project_snapshot().expect("same snapshot") == before);

        running.step(&expanded).expect("add and reorder pieces");
        let changed = inspect_ids(&mut running);
        assert_eq!(changed.len(), 6);
        assert!(first.iter().all(|(name, id)| changed.get(name) == Some(id)));
        running.step(&named(r#"{"do":"undo"}"#)).expect("undo edit");
        assert_eq!(inspect_ids(&mut running), first);
        running.step(&named(r#"{"do":"redo"}"#)).expect("redo edit");
        assert_eq!(inspect_ids(&mut running), changed);

        running.step(authored).expect("remove spare piece");
        assert_eq!(inspect_ids(&mut running), first);
        running.step(&expanded).expect("author a new spare piece");
        let replaced = inspect_ids(&mut running);
        assert_ne!(replaced["spare_interfacing"], changed["spare_interfacing"]);
        running
            .step(&named(r#"{"do":"save"}"#))
            .expect("save identities");
        replaced
    };
    {
        let mut reopened = Running::open(&session, &mut disk).expect("open saved session");
        reopened.step(&named(r#"{"do":"reopen"}"#)).expect("reopen");
        assert!(reopened.pattern().is_none());
        assert_eq!(inspect_ids(&mut reopened), saved_ids);
    }
    {
        let mut running = Running::open(&session, &mut disk).expect("open another replay");
        running
            .step(authored)
            .expect("replace the saved draft source");
        let retained = inspect_ids(&mut running);
        assert_eq!(retained.len(), 5);
        assert!(retained
            .iter()
            .all(|(name, id)| saved_ids.get(name) == Some(id)));
        running
            .step(&named(r#"{"do":"save"}"#))
            .expect("save the retained pieces");
    }
    let mut running = Running::open(&session, &mut disk).expect("open a replay after removal");
    running.step(&expanded).expect("author a replacement piece");
    assert_ne!(
        inspect_ids(&mut running)["spare_interfacing"],
        saved_ids["spare_interfacing"]
    );
}

#[test]
fn saved_boundary_declarations_are_distinct_and_mirrors_share_their_source() {
    let mut disk = first_save();
    let before = disk.image().clone();
    let transcript = run(
        &with_steps(
            r#"[{"do":"reopen"},{"do":"inspect_draft_pieces"},{"do":"draft"},{"do":"save"}]"#,
        ),
        &mut disk,
    );
    let report = result_of(&transcript[1]);
    let operation = |report: &Value, name| {
        report.as_object().expect("draft report")["pieces"]
            .as_list()
            .expect("authored pieces")
            .iter()
            .filter_map(Value::as_object)
            .find(|row| row["name"].as_text() == Some(name))
            .and_then(|row| row.get("edge_declaration"))
            .and_then(Value::as_text)
            .expect("bound original edge declaration")
            .parse::<EntityId>()
            .expect("canonical operation identity")
    };
    let front = operation(&report, "skirt_front");
    let back = operation(&report, "skirt_back_right");
    assert_ne!(front, back);
    assert_eq!(operation(&report, "skirt_back_left"), back);
    assert_ne!(
        operation(&report, "waistband"),
        operation(&report, "waistband_interfacing")
    );
    assert_eq!(result_of(&transcript[3]).as_text(), Some("unchanged"));
    assert_eq!(disk.image(), &before);

    let revised = run(
        &with_steps(
            r#"[
            {"do":"reopen"},
            {"do":"edit_edge","piece":"skirt_front","op":"split","edge":"cf","at":"1/2","into":["cf_a","cf_b"]},
            {"do":"save"},{"do":"reopen"},{"do":"inspect_draft_pieces"},{"do":"references"}
        ]"#,
        ),
        &mut disk,
    );
    assert_eq!(operation(&result_of(&revised[4]), "skirt_front"), front);
    let edits = |report: &Value| {
        report.as_object().expect("draft report")["pieces"]
            .as_list()
            .expect("pieces")
            .iter()
            .filter_map(Value::as_object)
            .find(|row| row["name"].as_text() == Some("skirt_front"))
            .and_then(|row| row.get("edge_edit_operations"))
            .and_then(Value::as_list)
            .expect("saved edge edit operation IDs")
            .iter()
            .map(|id| {
                id.as_text()
                    .expect("identity text")
                    .parse::<EntityId>()
                    .expect("operation ID")
            })
            .collect::<Vec<_>>()
    };
    assert!(edits(&report).is_empty());
    let split = edits(&result_of(&revised[4]));
    assert_eq!(split.len(), 1);
    assert_ne!(split[0], front);
    let report = result_of(&revised[5]);
    let topology = report
        .as_object()
        .expect("references")
        .get("net_topology")
        .and_then(Value::as_object)
        .expect("joined source ledger");
    assert_eq!(topology["revision"].as_text(), Some("1"));
    let operations = topology["operations"].as_list().expect("net operations");
    let recorded = operations
        .iter()
        .map(|operation| {
            operation.as_object().expect("operation")["id"]
                .as_text()
                .expect("operation identity")
        })
        .collect::<Vec<_>>();
    assert_eq!(recorded.len(), 5);
    let back = back.to_string();
    let split_id = split[0].to_string();
    assert_eq!(recorded.iter().filter(|id| **id == back).count(), 1);
    assert!(recorded.contains(&split_id.as_str()));
    let live = topology["live_edges"].as_list().expect("live edges");
    let fragments: Vec<_> = live
        .iter()
        .filter_map(Value::as_object)
        .filter(|edge| edge["creator"].as_text() == Some(&split_id))
        .map(|edge| edge["tag"].as_int().expect("local tag"))
        .collect();
    assert_eq!(fragments, [0, 1]);
    let boundaries = topology["piece_boundaries"].as_list().expect("piece order");
    let row = |name| {
        boundaries
            .iter()
            .filter_map(Value::as_object)
            .find(|row| row["name"].as_text() == Some(name))
            .expect("piece boundary row")
    };
    assert_eq!(
        boundaries
            .iter()
            .filter_map(Value::as_object)
            .filter_map(|row| row["name"].as_text())
            .collect::<Vec<_>>(),
        [
            "skirt_front",
            "skirt_back_right",
            "skirt_back_left",
            "waistband",
            "waistband_interfacing",
        ]
    );
    assert_ne!(row("skirt_back_right")["id"], row("skirt_back_left")["id"]);
    let right = row("skirt_back_right")["segments"]
        .as_list()
        .expect("right back");
    let left = row("skirt_back_left")["segments"]
        .as_list()
        .expect("left back");
    assert_eq!(right.len(), left.len());
    for (right, left) in right.iter().rev().zip(left) {
        let right = right.as_object().expect("right back edge");
        let left = left.as_object().expect("left back edge");
        assert_eq!(right["creator"], left["creator"]);
        assert_eq!(right["tag"], left["tag"]);
        assert_eq!(right["direction"].as_text(), Some("original"));
        assert_eq!(left["direction"].as_text(), Some("reversed"));
    }

    let history = run(
        &with_steps(
            r#"[
            {"do":"reopen"},
            {"do":"edit_edge","piece":"skirt_front","op":"reverse","edge":"cf_a"},
            {"do":"inspect_draft_pieces"},{"do":"undo"},{"do":"inspect_draft_pieces"},
            {"do":"redo"},{"do":"inspect_draft_pieces"},{"do":"save"},{"do":"reopen"},
            {"do":"inspect_draft_pieces"}
        ]"#,
        ),
        &mut disk,
    );
    let extended = edits(&result_of(&history[2]));
    assert_eq!(extended.len(), 2);
    assert!(extended.starts_with(&split));
    assert_ne!(extended[0], extended[1]);
    assert_eq!(edits(&result_of(&history[4])), split);
    assert_eq!(edits(&result_of(&history[6])), extended);
    assert_eq!(edits(&result_of(&history[9])), extended);
}

#[test]
fn a_legacy_draft_remains_readable_without_issuing_piece_ids() {
    let mut disk = first_save();
    let (mut store, _) = ProjectStore::open(&mut disk).expect("open store");
    let mut project = store.load().expect("load project").project;
    let draft_path = FilePath::new("draft.json").expect("draft path");
    let draft =
        std::str::from_utf8(project.file(&draft_path).expect("draft file")).expect("draft source");
    let Value::Object(mut legacy) = parse(draft).expect("draft document") else {
        panic!("a draft is an object");
    };
    assert!(legacy.remove("piece_identities").is_some());
    assert!(legacy.remove("edge_declarations").is_some());
    assert!(legacy.remove("edge_edit_operations").is_some());
    project
        .set_file(draft_path, Value::Object(legacy).to_text())
        .expect("legacy draft");
    store.save(&project).expect("install legacy fixture");
    let before = disk.image().clone();
    let transcript = run(
        &with_steps(
            r#"[{"do":"reopen"},{"do":"inspect_draft_pieces"},{"do":"draft"},{"do":"references"},{"do":"save"}]"#,
        ),
        &mut disk,
    );
    let report = result_of(&transcript[1]);
    let pieces = report.as_object().expect("draft")["pieces"]
        .as_list()
        .expect("pieces");
    assert_eq!(pieces.len(), 5);
    assert!(pieces
        .iter()
        .all(|row| row.as_object().expect("piece")["id"] == Value::Null));
    let references = result_of(&transcript[3]);
    assert!(!references
        .as_object()
        .expect("references")
        .contains_key("net_topology"));
    assert_eq!(result_of(&transcript[4]).as_text(), Some("unchanged"));
    assert_eq!(disk.image(), &before);
}

#[test]
fn a_saved_piece_id_must_fit_the_issuance_counter() {
    let mut disk = first_save();
    let (mut store, _) = ProjectStore::open(&mut disk).expect("open store");
    let mut project = store.load().expect("load project").project;
    project.set_field("identities_issued", Value::Text("4294967296".to_owned()));
    store.save(&project).expect("install bad counter");
    let before = disk.image().clone();
    let failure =
        replay(&with_steps(r#"[{"do":"reopen"}]"#), &mut disk).expect_err("reopen refusal");
    assert!(failure
        .to_value()
        .to_text()
        .contains("the saved counter did not issue the identity"));
    assert_eq!(disk.image(), &before);
}

#[test]
fn a_refused_reopen_keeps_the_current_draft_and_history() {
    let session = parse(SKIRT).expect("valid reference session");
    let steps = session.as_object().expect("session")["steps"]
        .as_list()
        .expect("steps");
    let authored = steps
        .iter()
        .find(|step| step.as_object().expect("step")["do"].as_text() == Some("draft"))
        .expect("authored draft step");
    let change =
        parse(r#"{"do":"change","token":"hip_girth","um":1000000}"#).expect("measurement edit");
    let draw = parse(r#"{"do":"draft"}"#).expect("redraw step");
    let reopen = parse(r#"{"do":"reopen"}"#).expect("reopen step");
    let undo = parse(r#"{"do":"undo"}"#).expect("undo step");

    for (field, invalid) in [("maximum_issued_revision", "damaged"), ("revision", "1")] {
        let mut disk = first_save();
        let (mut store, _) = ProjectStore::open(&mut disk).expect("open store");
        let mut malformed = store.load().expect("load saved draft").project;
        malformed.set_field(field, Value::Text(invalid.to_owned()));
        store.save(&malformed).expect("save the malformed project");
        let saved = disk.image().clone();

        {
            let mut running = Running::open(&session, &mut disk).expect("open live session");
            running.step(authored).expect("author a draft");
            running.step(&change).expect("edit a measurement");
            running.step(&draw).expect("draw the edited draft");
            let snapshot = running.project_snapshot().expect("snapshot the live draft");
            let inputs = running.inputs();
            let trace = running.trace();
            let drawing =
                sc_artifacts::to_canonical_text(running.pattern().expect("current drawing"));

            let refusal = running.step(&reopen).expect_err("reopen must refuse");
            assert_eq!(
                refusal.to_value().as_object().expect("failure")["failed"].as_text(),
                Some("reopen")
            );
            assert_eq!(running.inputs(), inputs, "{field}");
            assert!(
                running.project_snapshot().expect("live draft retained") == snapshot,
                "{field}"
            );
            assert_eq!(running.trace(), trace);
            assert_eq!(
                sc_artifacts::to_canonical_text(running.pattern().expect("drawing retained")),
                drawing
            );
            running.step(&undo).expect("undo still works");
            assert_eq!(running.revision(), "0");
        }
        assert_eq!(disk.image(), &saved, "a refused reopen leaves disk alone");
    }
}

#[test]
fn a_project_holds_how_to_draw_the_pattern_and_never_the_drawing() {
    let disk = first_save();
    let description = parse(&saved_file(&disk, "draft.json")).expect("canonical text");
    let fields = description.as_object().expect("an object");
    assert_eq!(fields["style"].as_text(), Some("reference_skirt"));
    assert_eq!(fields["pieces"].as_list().expect("pieces").len(), 5);
    assert!(
        !fields.contains_key("do"),
        "a step's verb is not part of the design"
    );
    // Derived data is never authoritative, so nothing under the project's own files is a drawing. Exports stay what they are: files.
    let derived: Vec<String> = disk
        .list()
        .expect("lists")
        .iter()
        .map(|path| path.as_str().to_owned())
        .filter(|path| path.contains("pattern") || path.contains("drawn"))
        .collect();
    assert!(derived.is_empty(), "{derived:?}");
}

#[test]
fn saving_what_was_loaded_writes_nothing_and_leaves_every_byte() {
    let mut disk = first_save();
    let before = disk.image().clone();
    let records = run(&with_steps(r#"[{"do":"reopen"},{"do":"save"}]"#), &mut disk);
    assert_eq!(disk.image(), &before, "save, load, save is byte-identical");
    assert_eq!(
        result_of(&records[1]).as_text(),
        Some("unchanged"),
        "and it knows it wrote nothing: {:?}",
        records[1]
    );
    // Twice over, and after drawing again: a draft changes no authored content.
    run(
        &with_steps(
            r#"[{"do":"reopen"},{"do":"draft"},{"do":"save"},{"do":"reopen"},{"do":"save"}]"#,
        ),
        &mut disk,
    );
    assert_eq!(disk.image(), &before);
}

#[test]
fn a_reopened_project_draws_the_same_bytes_with_no_pieces_named() {
    let mut disk = first_save();
    run(
        &with_steps(
            r#"[{"do":"reopen"},{"do":"draft"},
            {"do":"export_pattern","format":"canonical","path":"again/skirt.json"},
            {"do":"export_pattern","format":"dxf","semantics":"cut_as_1","path":"again/skirt.dxf"},
            {"do":"save"}]"#,
        ),
        &mut disk,
    );
    assert_eq!(
        sha256_hex(saved_file(&disk, "again/skirt.json").as_bytes()),
        CANONICAL_SHA256
    );
    assert_eq!(
        sha256_hex(saved_file(&disk, "again/skirt.dxf").as_bytes()),
        DXF_SHA256
    );
}

#[test]
fn reopening_ignores_what_the_session_file_says_and_keeps_what_the_project_saved() {
    // A session opening a project states an opening of its own, which must not leak past a reopen.
    let mut disk = first_save();
    let mut session = with_steps(
        r#"[{"do":"reopen"},{"do":"draft"},{"do":"export_pattern","format":"canonical","path":"again/skirt.json"},{"do":"save"}]"#,
    );
    let Value::Object(fields) = &mut session else {
        panic!("an object")
    };
    if let Some(Value::List(inputs)) = fields.get_mut("inputs") {
        for input in inputs {
            if let Value::Object(entry) = input {
                if entry.get("token").and_then(Value::as_text) == Some("hip_girth") {
                    entry.insert("um".to_owned(), Value::Int(1_500_000));
                }
            }
        }
    }
    run(&session, &mut disk);
    assert_eq!(
        sha256_hex(saved_file(&disk, "again/skirt.json").as_bytes()),
        CANONICAL_SHA256
    );
}

#[test]
fn an_edit_after_reopening_gives_exactly_what_the_same_edit_gives_before_saving() {
    let edit = r#"{"do":"change","token":"hip_girth","um":1000000},{"do":"draft"},{"do":"export_pattern","format":"canonical","path":"out.json"},{"do":"save"}"#;
    let mut straight = first_save();
    // Straight through, on one bus, with no reopen: the draft restates nothing because the session drew in the first run's own bus only.
    let mut through = MemoryRepository::new();
    let opening = parse(SKIRT).expect("valid");
    let steps = opening.as_object().expect("a session")["steps"]
        .as_list()
        .expect("steps")
        .to_vec();
    let first_draft = steps
        .iter()
        .find(|step| step.as_object().expect("a step")["do"].as_text() == Some("draft"))
        .expect("a draft")
        .to_text();
    run(
        &with_steps(&format!(r#"[{first_draft},{edit}]"#)),
        &mut through,
    );
    // Across a save and a reopen.
    run(
        &with_steps(&format!(r#"[{{"do":"reopen"}},{edit}]"#)),
        &mut straight,
    );
    let (one, two) = (
        saved_file(&through, "out.json"),
        saved_file(&straight, "out.json"),
    );
    let one = from_canonical_text(&one).expect("reads");
    let two = from_canonical_text(&two).expect("reads");
    assert_eq!(
        one.pieces, two.pieces,
        "the same geometry and data, every piece"
    );
}

// One design whose width follows an input, and another that states the same number. Same contours, different intent.
fn intent(recipe: &str) -> Value {
    parse(&format!(
        r#"{{"format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV",
        "inputs":[{{"token":"width","um":200000}},{{"token":"height","um":100000}}],
        "recipe":"{recipe}\n",
        "steps":[{{"do":"draft","style":"panel","size":"M","pieces":[{{
          "name":"panel","quantity":1,"start":["zero","zero"],
          "edges":[{{"to":["panel_width","zero"],"width":"zero","corner":"miter"}},
                   {{"to":["panel_width","height"],"width":"zero","corner":"miter"}},
                   {{"to":["zero","height"],"width":"zero","corner":"miter"}},
                   {{"to":["zero","zero"],"width":"zero","corner":"miter"}}],
          "grain":[[["zero","zero"],["zero","height"]]]
        }}]}},
        {{"do":"export_pattern","format":"canonical","path":"out.json"}},
        {{"do":"save"}}]}}"#
    ))
    .expect("valid")
}

#[test]
fn two_designs_with_identical_contours_and_different_intent_stay_distinct() {
    let (mut follows, mut states) = (MemoryRepository::new(), MemoryRepository::new());
    run(&intent("let panel_width: length = width"), &mut follows);
    run(&intent("let panel_width: length = 200 mm"), &mut states);
    // What a file can show is the same.
    let (a, b) = (
        saved_file(&follows, "out.json"),
        saved_file(&states, "out.json"),
    );
    assert_eq!(
        compare(&a, &b, 0).expect("both read"),
        Comparison::Identical,
        "identical contours"
    );
    // What the project knows is not.
    assert_ne!(
        saved_file(&follows, "recipe.formula"),
        saved_file(&states, "recipe.formula")
    );
    // And the difference is real, after a save and a load: change the input, and only the one that follows it moves.
    let next = r#"[{"do":"reopen"},{"do":"change","token":"width","um":300000},{"do":"draft"},
        {"do":"export_pattern","format":"canonical","path":"out.json"},{"do":"save"}]"#;
    for disk in [&mut follows, &mut states] {
        let mut session = intent("");
        let Value::Object(fields) = &mut session else {
            panic!("an object")
        };
        fields.insert("steps".to_owned(), parse(next).expect("valid"));
        fields.insert(
            "recipe".to_owned(),
            Value::Text("let unused: length = 1 mm\n".to_owned()),
        );
        run(&session, disk);
    }
    let widest = |disk: &MemoryRepository| {
        let pattern = from_canonical_text(&saved_file(disk, "out.json")).expect("reads");
        pattern.pieces[0]
            .cut
            .iter()
            .map(|at| at.x())
            .max()
            .expect("points")
    };
    assert_eq!(widest(&follows), 300_000);
    assert_eq!(widest(&states), 200_000);
    assert!(matches!(
        compare(
            &saved_file(&follows, "out.json"),
            &saved_file(&states, "out.json"),
            0
        )
        .expect("both read"),
        Comparison::Different(_)
    ));
}

#[test]
fn undo_does_not_cross_a_reopen_and_says_so() {
    let mut disk = first_save();
    run(
        &with_steps(r#"[{"do":"change","token":"hip_girth","um":1000000},{"do":"save"}]"#),
        &mut disk,
    );
    let failure = replay(&with_steps(r#"[{"do":"reopen"},{"do":"undo"}]"#), &mut disk)
        .expect_err("no history")
        .to_value();
    assert_eq!(
        failure.as_object().expect("a diagnostic")["failed"].as_text(),
        Some("nothing_to_change")
    );
}

#[test]
fn revisions_carry_on_across_a_reopen_and_are_never_issued_twice() {
    let mut disk = first_save();
    let records = run(
        &with_steps(
            r#"[{"do":"change","token":"hip_girth","um":1000000},{"do":"save"},{"do":"reopen"},{"do":"change","token":"hip_girth","um":1010000}]"#,
        ),
        &mut disk,
    );
    let revisions: Vec<&str> = records
        .iter()
        .map(|record| {
            record.as_object().expect("a record")["revision"]
                .as_text()
                .expect("text")
        })
        .collect();
    assert_eq!(revisions, ["1", "1", "1", "2"]);
}

#[test]
fn a_project_saved_before_anything_was_drafted_reopens_and_a_draft_says_what_is_missing() {
    let mut disk = MemoryRepository::new();
    run(&with_steps(r#"[{"do":"save"},{"do":"reopen"}]"#), &mut disk);
    let failure = replay(
        &with_steps(r#"[{"do":"reopen"},{"do":"draft"}]"#),
        &mut disk,
    )
    .expect_err("nothing to draw")
    .to_value();
    let fields = failure.as_object().expect("a diagnostic");
    assert_eq!(fields["failed"].as_text(), Some("draft"));
    assert!(
        fields["message"]
            .as_text()
            .expect("text")
            .contains("saved none"),
        "{failure:?}"
    );
}

#[test]
fn a_description_that_cannot_be_read_is_refused_by_name_rather_than_ignored() {
    // A file edited on disk outside a commit is not detected yet, as the store's chapter says. One that cannot be read must not pass for no description.
    let mut disk = first_save();
    let found: Vec<FilePath> = disk
        .list()
        .expect("lists")
        .into_iter()
        .filter(|path| path.as_str().ends_with("draft.json"))
        .collect();
    let [path] = found.as_slice() else {
        panic!("{found:?}")
    };
    disk.write(path, b"not a description").expect("writes");
    let failure = replay(&with_steps(r#"[{"do":"reopen"}]"#), &mut disk)
        .expect_err("unreadable")
        .to_value();
    assert_eq!(
        failure.as_object().expect("a diagnostic")["failed"].as_text(),
        Some("reopen"),
        "{failure:?}"
    );
    disk.write(path, b"[]").expect("writes");
    let failure = replay(&with_steps(r#"[{"do":"reopen"}]"#), &mut disk)
        .expect_err("not an object")
        .to_value();
    assert!(
        failure.as_object().expect("a diagnostic")["message"]
            .as_text()
            .expect("text")
            .contains("must hold an object"),
        "{failure:?}"
    );
}

#[test]
fn a_literal_written_in_another_unit_changes_nothing() {
    // Unit conversion, metamorphic: the same length written differently is the same design, down to the byte.
    let rewritten = SKIRT
        .replace(
            "let notch_depth: length = 5 mm",
            "let notch_depth: length = 0.5 cm",
        )
        .replace(
            "let label_y: length = waist_to_hip + 40 mm",
            "let label_y: length = waist_to_hip + 4 cm",
        )
        .replace(
            "let label_lower_y: length = label_y + 16 mm",
            "let label_lower_y: length = label_y + 16000 um",
        );
    assert_ne!(rewritten, SKIRT);
    let mut disk = MemoryRepository::new();
    replay(&parse(&rewritten).expect("valid"), &mut disk)
        .unwrap_or_else(|failure| panic!("{failure:?}"));
    assert_eq!(
        sha256_hex(file(&disk, "exports/reference-skirt.canonical.json").as_bytes()),
        CANONICAL_SHA256
    );
    // An inch is exactly 25.4 mm, so a metric literal and an inch literal of one length are one design.
    let inches = SKIRT.replace(
        "let notch_depth: length = 5 mm",
        "let notch_depth: length = 25.4 mm",
    );
    let exact = SKIRT.replace(
        "let notch_depth: length = 5 mm",
        "let notch_depth: length = 1 in",
    );
    let (mut a, mut b) = (MemoryRepository::new(), MemoryRepository::new());
    replay(&parse(&inches).expect("valid"), &mut a).unwrap_or_else(|failure| panic!("{failure:?}"));
    replay(&parse(&exact).expect("valid"), &mut b).unwrap_or_else(|failure| panic!("{failure:?}"));
    assert_eq!(
        file(&a, "exports/reference-skirt.canonical.json"),
        file(&b, "exports/reference-skirt.canonical.json")
    );
}

fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut waiting = vec![root.to_path_buf()];
    while let Some(directory) = waiting.pop() {
        for entry in std::fs::read_dir(&directory).expect("reads") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                waiting.push(path);
            } else {
                found.insert(
                    path.strip_prefix(root).expect("inside").to_path_buf(),
                    std::fs::read(&path).expect("reads"),
                );
            }
        }
    }
    found
}

#[test]
fn the_real_program_saves_loads_and_saves_a_real_directory_to_the_same_bytes_in_another_locale() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sc-cli-save-load");
    if base.exists() {
        std::fs::remove_dir_all(&base).expect("clears the last run");
    }
    std::fs::create_dir_all(&base).expect("creates");
    let project = base.join("project");
    let session = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/reference-skirt/session.json"
    );
    let program = |session: &Path, zone: &str, locale: &str| {
        let done = Command::new(env!("CARGO_BIN_EXE_stitchcad"))
            .args([
                "replay",
                session.to_str().expect("a path"),
                project.to_str().expect("a path"),
            ])
            .env("LC_ALL", locale)
            .env("TZ", zone)
            .output()
            .expect("the program runs");
        assert!(
            done.status.success(),
            "{}",
            String::from_utf8_lossy(&done.stdout)
        );
    };
    program(Path::new(session), "Asia/Tokyo", "C");
    let before = tree(&project);
    assert!(
        before.keys().any(|path| path.ends_with("draft.json")),
        "{:?}",
        before.keys()
    );
    let reopen = base.join("reopen.json");
    std::fs::write(
        &reopen,
        with_steps(r#"[{"do":"reopen"},{"do":"draft"},{"do":"save"}]"#).to_text(),
    )
    .expect("writes");
    program(&reopen, "America/Lima", "fr_FR.UTF-8");
    assert_eq!(tree(&project), before, "not one byte moved");
}
