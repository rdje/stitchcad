//! The dev shell on the reference skirt: every edit is a bus step, the recording replays to the same result, and looking changes nothing.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation
)]
use sc_cli::{replay, STEPS};
use sc_store::{parse, FilePath, MemoryRepository, Repository, Value};
use sc_viewer::shell::{Shell, COVERAGE, PIXEL_UNITS};
use sc_viewer::{image_from_text, image_to_text};
use std::collections::BTreeMap;

const SKIRT: &str = include_str!("../../../conformance/reference-skirt/session.json");
const CHAPTER: &str = include_str!("../../../docs/book/src/spec/dev-shell.md");
const SIZE: (i64, i64) = (1400, 900);

fn open() -> Shell {
    Shell::open(SKIRT, SIZE).expect("the skirt opens")
}

fn act(shell: &mut Shell, action: &str) -> BTreeMap<String, Value> {
    shell.act(action).as_object().expect("a state").clone()
}

fn status(state: &BTreeMap<String, Value>) -> &str {
    state["status"].as_text().expect("text")
}

fn failed(state: &BTreeMap<String, Value>) -> bool {
    state["failed"] == Value::Bool(true)
}

fn input(state: &BTreeMap<String, Value>, token: &str) -> i64 {
    state["inputs"]
        .as_list()
        .expect("inputs")
        .iter()
        .map(|item| item.as_object().expect("an input"))
        .find(|item| item["token"].as_text() == Some(token))
        .expect("the input")["um"]
        .as_int()
        .expect("a number")
}

// Each cut line, in pixels, as the page would draw it.
fn cuts(state: &BTreeMap<String, Value>) -> Vec<Vec<(f64, f64)>> {
    state["lines"]
        .as_list()
        .expect("lines")
        .iter()
        .map(|item| item.as_object().expect("a line"))
        .filter(|item| item["kind"].as_text() == Some("cut"))
        .map(|item| {
            item["points"]
                .as_list()
                .expect("points")
                .chunks(2)
                .map(|pair| {
                    (
                        pair[0].as_int().expect("x") as f64 / PIXEL_UNITS as f64,
                        pair[1].as_int().expect("y") as f64 / PIXEL_UNITS as f64,
                    )
                })
                .collect()
        })
        .collect()
}

fn file_of(disk: &MemoryRepository, name: &str) -> Vec<u8> {
    disk.read(&FilePath::new(name).expect("a path"))
        .expect("reads")
        .unwrap_or_else(|| panic!("{name} is missing"))
}

fn hex(text: &str) -> Vec<u8> {
    text.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).expect("text"), 16).expect("hex"))
        .collect()
}

#[test]
fn a_saved_project_redraws_at_its_saved_revision() {
    let mut editor = open();
    assert!(!failed(&act(
        &mut editor,
        r#"{"do":"change","token":"hip_girth","um":1000000}"#,
    )));
    assert!(!failed(&act(&mut editor, r#"{"do":"save"}"#)));
    let expected = act(&mut editor, r#"{"do":"fit"}"#);
    assert_ne!(expected["revision"].as_text(), Some("0"));

    let mut repository = MemoryRepository::new();
    replay(&editor.recording(), &mut repository).expect("save the edited skirt");
    let image = image_to_text(&repository);
    let viewer = Shell::open_project(&image, SIZE).expect("open the saved project");
    let state = viewer.opening_state();
    let state = state.as_object().expect("a viewport state");
    assert!(!failed(state));
    assert_eq!(state["revision"], expected["revision"]);
    assert_eq!(input(state, "hip_girth"), 1_000_000);
    assert_eq!(state["piece_count"], Value::Int(5));
    let size_set = state["size_set"].as_object().expect("declared size set");
    assert_eq!(size_set["sample"].as_text(), Some("M"));
    assert_eq!(size_set["design_revision"], state["revision"]);
    let sizes: Vec<_> = size_set["declared_sizes"]
        .as_list()
        .expect("size order")
        .iter()
        .map(|size| {
            size.as_object().expect("size")["name"]
                .as_text()
                .expect("name")
        })
        .collect();
    assert_eq!(sizes, ["XS", "S", "M", "L", "XL"]);
    assert!(!state.contains_key("size_set_diagnostic"));
    let rows = state["piece_list"].as_list().expect("piece list");
    let pieces: Vec<_> = rows
        .iter()
        .map(|piece| {
            let fields = piece.as_object().expect("piece fields");
            (
                fields["name"].as_text().expect("name"),
                fields["size"].as_text().expect("size"),
                fields["quantity"].as_int().expect("cut count"),
            )
        })
        .collect();
    assert_eq!(
        pieces,
        [
            ("skirt_back_left", "M", 1),
            ("skirt_back_right", "M", 1),
            ("skirt_front", "M", 1),
            ("waistband", "M", 1),
            ("waistband_interfacing", "M", 1),
        ]
    );
    let front_index = pieces
        .iter()
        .position(|(name, _, _)| *name == "skirt_front")
        .expect("front row");
    let front = rows[front_index].as_object().expect("a piece");
    assert_eq!(front["layer_index"], Value::Null);
    assert_eq!(front["cut_instructions"], Value::Null);
    assert_eq!(front["material_assignment"], Value::Null);
    assert!(!state.contains_key("cut_plan_diagnostic"));
    assert!(!state.contains_key("materials_diagnostic"));
    let front_labels: Vec<_> = front["labels"]
        .as_list()
        .expect("labels")
        .iter()
        .map(|label| label.as_text().expect("label text"))
        .collect();
    assert_eq!(
        front_labels,
        [
            "skirt_front, size M, cut 1, shell, colorway not specified",
            "place on fold at CF",
        ]
    );
    assert_eq!(cuts(state), cuts(&expected));
    assert!(state["lines"].as_list().expect("lines").iter().any(|line| {
        line.as_object()
            .and_then(|line| line.get("kind"))
            .and_then(Value::as_text)
            == Some("sew")
    }));

    replay(&viewer.recording(), &mut repository).expect("replay the saved-project opening");
    assert_eq!(image_to_text(&repository), image);
}

#[test]
fn saved_piece_material_inspection_keeps_full_revision_precision() {
    let mut editor = open();
    let image = editor.save_project_image().expect("save the skirt");
    let mut repository = image_from_text(&image).expect("read image");
    let draft = file_of(&repository, "draft.json");
    let Value::Object(mut description) =
        parse(std::str::from_utf8(&draft).expect("draft text")).expect("draft description")
    else {
        panic!("the draft must be an object");
    };
    let materials = parse(
        r#"{"declarations":[{
            "id":"0000000000000000000000000A",
            "name":"Main cloth",
            "revision":9223372036854775807,
            "source":"0000000000000000000000000B"
        }],"assignments":{
            "skirt_front":{"material_id":"0000000000000000000000000A"},
            "waistband":{"unresolved":"choose waistband cloth"}
        }}"#,
    )
    .expect("material declarations");
    description.insert("release_materials".to_owned(), materials);
    repository
        .write(
            &FilePath::new("draft.json").expect("draft path"),
            Value::Object(description).to_text().as_bytes(),
        )
        .expect("write the declared materials");

    let image = image_to_text(&repository);
    let mut viewer = Shell::open_project(&image, SIZE).expect("reopen the saved draft");
    let opening = viewer.opening_state();
    let fields = opening.as_object().expect("opening state");
    assert!(!failed(fields), "{}", status(fields));
    assert!(!fields.contains_key("materials_diagnostic"));
    let rows = fields["piece_list"].as_list().expect("draft pieces");
    let material = |piece: &str| {
        &rows
            .iter()
            .filter_map(Value::as_object)
            .find(|row| row["name"].as_text() == Some(piece))
            .expect("the named piece")["material_assignment"]
    };
    assert_eq!(
        material("skirt_front"),
        &parse(r#"{"state":"known","name":"Main cloth","revision":"9223372036854775807","source":"0000000000000000000000000B"}"#)
            .expect("exact material reference")
    );
    assert_eq!(
        material("waistband"),
        &parse(r#"{"state":"unknown","reason":"choose waistband cloth"}"#).expect("open reason")
    );
    assert_eq!(
        material("waistband_interfacing"),
        &parse(r#"{"state":"unknown"}"#).expect("open assignment")
    );
    assert_eq!(viewer.save_project_image().expect("save project"), image);
}

#[test]
fn a_named_piece_selects_its_closed_cut_line_without_editing_the_draft() {
    let mut shell = open();
    let opened = shell.opening_state();
    let opened = opened.as_object().expect("an opening state");
    let recording = shell.recording();
    let front_index = opened["piece_list"]
        .as_list()
        .expect("pieces")
        .iter()
        .position(|piece| {
            piece.as_object().expect("a piece")["name"].as_text() == Some("skirt_front")
        })
        .expect("a front piece");

    for action in [
        r#"{"do":"select_piece","piece":"skirt_front"}"#,
        r#"{"do":"pan","x":35,"y":-20}"#,
        r#"{"do":"zoom","closer":true,"x":300,"y":200}"#,
        r#"{"do":"fit"}"#,
    ] {
        let state = act(&mut shell, action);
        assert!(!failed(&state), "{action}: {}", status(&state));
        let selected = state["selected"].as_object().expect("a selected piece");
        let cut = state["lines"]
            .as_list()
            .expect("lines")
            .iter()
            .map(|line| line.as_object().expect("a line"))
            .filter(|line| line["kind"].as_text() == Some("cut"))
            .nth(front_index)
            .expect("the front cut line");
        assert_eq!(selected["piece"].as_text(), Some("skirt_front"));
        assert_eq!(selected["kind"].as_text(), Some("piece"));
        assert_eq!(selected["points"], cut["points"]);
        let points = selected["points"].as_list().expect("points");
        assert!(points.len() > 4);
        assert_eq!(points[..2], points[points.len() - 2..]);
        assert_eq!(state["revision"], opened["revision"]);
    }
    let before_refusal = shell.state();
    let refused = act(&mut shell, r#"{"do":"select_piece","piece":"missing"}"#);
    assert!(failed(&refused));
    assert_eq!(
        refused["selected"],
        before_refusal.as_object().expect("state")["selected"]
    );
    assert_eq!(
        act(&mut shell, r#"{"do":"pick","x":0,"y":0}"#)["selected"],
        Value::Null
    );
    assert_eq!(shell.recording(), recording);
}

#[test]
fn a_project_image_saves_the_current_revision_and_keeps_project_files() {
    let mut editor = open();
    assert!(!failed(&act(&mut editor, r#"{"do":"save"}"#)));
    let mut repository = MemoryRepository::new();
    replay(&editor.recording(), &mut repository).expect("save the original project");
    let note = FilePath::new("notes/fitting.txt").expect("valid path");
    repository
        .write(&note, b"First fitting\n")
        .expect("write a note");

    let mut viewer =
        Shell::open_project(&image_to_text(&repository), SIZE).expect("open the image");
    assert!(!failed(&act(
        &mut viewer,
        r#"{"do":"change","token":"hip_girth","um":1000000}"#,
    )));
    assert!(!failed(&act(
        &mut viewer,
        r#"{"do":"export_pattern","format":"dxf","semantics":"cut_as_1","path":"exports/fitting.dxf"}"#,
    )));
    let image = viewer.save_project_image().expect("save the edited image");
    assert_eq!(viewer.save_project_image().expect("save again"), image);
    let saved = image_from_text(&image).expect("decode the saved image");
    assert_eq!(file_of(&saved, "notes/fitting.txt"), b"First fitting\n");
    assert!(!file_of(&saved, "exports/fitting.dxf.record.json").is_empty());

    let reopened = Shell::open_project(&image, SIZE).expect("reopen the edited image");
    let state = reopened.state();
    let state = state.as_object().expect("a viewport state");
    assert!(!failed(state));
    assert_eq!(state["revision"].as_text(), Some("1"));
    assert_eq!(input(state, "hip_girth"), 1_000_000);

    replay(&viewer.recording(), &mut repository).expect("replay the save");
    assert_eq!(image_to_text(&repository), image);
}

#[test]
fn a_project_snapshot_copies_unsaved_geometry_without_saving_or_recording_it() {
    let mut editor = open();
    let original = editor.save_project_image().expect("save the original");
    let mut viewer = Shell::open_project(&original, SIZE).expect("open the saved project");
    let before = viewer.state();
    let changed = act(
        &mut viewer,
        r#"{"do":"change","token":"hip_girth","um":1000000}"#,
    );
    assert!(!failed(&changed));
    let recording = viewer.recording();

    let image = viewer
        .project_snapshot_image()
        .expect("copy the open project");
    let copy = Shell::open_project(&image, SIZE).expect("open the independent copy");
    let state = copy.state();
    let state = state.as_object().expect("a copied viewport state");
    assert_eq!(state["revision"], changed["revision"]);
    assert_eq!(input(state, "hip_girth"), 1_000_000);
    assert_eq!(viewer.recording(), recording);

    let reopened = act(&mut viewer, r#"{"do":"reopen"}"#);
    assert!(!failed(&reopened));
    assert_eq!(
        reopened["revision"],
        before.as_object().expect("original state")["revision"]
    );
    assert_ne!(input(&reopened, "hip_girth"), 1_000_000);
}

#[test]
fn an_undrawable_saved_draft_retains_authored_pieces() {
    let image = open().save_project_image().expect("save the skirt");
    let mut repository = image_from_text(&image).expect("read image");
    let draft = file_of(&repository, "draft.json");
    let Value::Object(mut description) =
        parse(std::str::from_utf8(&draft).expect("draft text")).expect("draft description")
    else {
        panic!("the draft must be an object");
    };
    let Some(Value::List(pieces)) = description.get_mut("pieces") else {
        panic!("authored pieces");
    };
    let Value::Object(front) = &mut pieces[0] else {
        panic!("the first piece");
    };
    front.insert("edges".to_owned(), Value::List(Vec::new()));
    repository
        .write(
            &FilePath::new("draft.json").expect("draft path"),
            Value::Object(description).to_text().as_bytes(),
        )
        .expect("save the undrawable description");

    let image = image_to_text(&repository);
    let viewer = Shell::open_project(&image, SIZE).expect("open the saved draft");
    let opening = viewer.opening_state();
    let fields = opening.as_object().expect("opening state");
    assert!(failed(fields));
    assert!(status(fields).starts_with("Drawing unavailable."));
    assert_eq!(fields["revision"].as_text(), Some("0"));
    assert_eq!(fields["piece_count"], Value::Int(0));
    assert_eq!(fields["piece_list"], Value::List(Vec::new()));
    let draft = fields
        .get("authored_draft")
        .and_then(Value::as_object)
        .expect("authored pieces remain available");
    assert_eq!(draft["size"].as_text(), Some("M"));
    let rows = draft["pieces"].as_list().expect("pieces in saved order");
    assert_eq!(rows.len(), 5);
    let front = rows[0].as_object().expect("front row");
    assert_eq!(front["name"].as_text(), Some("skirt_front"));
    assert!(!front.contains_key("cut_copies"));
    let mirror = rows[2].as_object().expect("left back row");
    assert_eq!(mirror["name"].as_text(), Some("skirt_back_left"));
    assert_eq!(mirror["mirror_of"].as_text(), Some("skirt_back_right"));
    assert_eq!(mirror["quantity"].as_int(), Some(1));
    assert_eq!(viewer.project_snapshot_image().expect("snapshot"), image);
}

fn bound_panel_session() -> Value {
    parse(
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
    .expect("bound panel")
}

#[test]
fn opening_a_bound_draft_returns_named_cut_copies() {
    let session = bound_panel_session();
    let mut repository = MemoryRepository::new();
    replay(&session, &mut repository).expect("save the panel");
    let image = image_to_text(&repository);
    let mut viewer = Shell::open_project(&image, SIZE).expect("open the bound panel");
    let recording = viewer.recording();
    let state = viewer.opening_state();
    let state = state.as_object().expect("opening state");
    let row = state["piece_list"].as_list().expect("pieces in name order")[0]
        .as_object()
        .expect("panel");
    let copies = row["cut_copies"].as_list().expect("named copies");
    assert_eq!(copies.len(), 2);
    let first = copies[0].as_object().expect("first copy");
    let second = copies[1].as_object().expect("second copy");
    assert_ne!(first["id"], second["id"]);
    assert_eq!(first["name"].as_text(), Some("first cloth"));
    assert_eq!(first["orientation"].as_text(), Some("authored"));
    assert_eq!(second["name"].as_text(), Some("second cloth"));
    assert_eq!(second["orientation"].as_text(), Some("reflected"));
    assert_eq!(viewer.recording(), recording);
    assert_eq!(viewer.project_snapshot_image().expect("snapshot"), image);

    let original_cut = cuts(state);
    let widened = act(&mut viewer, r#"{"do":"change","token":"w","um":110000}"#);
    assert!(!failed(&widened), "{}", status(&widened));
    assert_eq!(widened["revision"].as_text(), Some("1"));
    let wider_cut = cuts(&widened);
    assert_ne!(wider_cut, original_cut);
    let undone = act(&mut viewer, r#"{"do":"undo"}"#);
    assert!(!failed(&undone), "{}", status(&undone));
    assert_eq!(undone["revision"].as_text(), Some("0"));
    assert_eq!(cuts(&undone), original_cut);
    let redone = act(&mut viewer, r#"{"do":"redo"}"#);
    assert!(!failed(&redone), "{}", status(&redone));
    assert_eq!(redone["revision"].as_text(), Some("1"));
    assert_eq!(cuts(&redone), wider_cut);
    let invalid = act(&mut viewer, r#"{"do":"change","token":"w","um":0}"#);
    assert!(failed(&invalid));
    assert!(status(&invalid).contains("was taken back"));
    assert_eq!(invalid["revision"].as_text(), Some("1"));
    assert_eq!(input(&invalid, "w"), 110000);
    assert_eq!(cuts(&invalid), wider_cut);
    let redrawn = viewer.opening_state();
    let redrawn = redrawn.as_object().expect("redrawn state");
    assert_eq!(redrawn["piece_list"], state["piece_list"]);

    let exported = act(
        &mut viewer,
        r#"{"do":"export_pattern","format":"canonical","path":"exports/panel.json"}"#,
    );
    assert!(!failed(&exported), "{}", status(&exported));
    let saved = viewer
        .save_project_image()
        .expect("saves the reflowed panel");
    let reopened = Shell::open_project(&saved, SIZE).expect("reopens the exported project");
    let reopened = reopened.opening_state();
    let reopened = reopened.as_object().expect("reopened state");
    assert_eq!(reopened["revision"].as_text(), Some("1"));
    assert_eq!(reopened["can_redo"], Value::Bool(false));
    assert_eq!(reopened["piece_list"], state["piece_list"]);

    replay(&viewer.recording(), &mut repository).expect("CLI replays from the same saved panel");
    assert_eq!(image_to_text(&repository), saved);
    let file = exported["file"].as_object().expect("exported file");
    assert_eq!(
        hex(file["hex"].as_text().expect("export bytes")),
        file_of(&repository, "exports/panel.json")
    );
}

#[test]
fn repairing_an_undrawable_panel_restores_its_piece_inspector() {
    let Value::Object(mut session) = bound_panel_session() else {
        panic!("bound panel session");
    };
    let Some(Value::List(steps)) = session.get_mut("steps") else {
        panic!("panel steps");
    };
    steps.insert(
        1,
        parse(r#"{"do":"change","token":"w","um":0}"#).expect("zero-width edit"),
    );
    let mut disk = MemoryRepository::new();
    replay(&Value::Object(session), &mut disk).expect("save an open panel");
    let mut viewer =
        Shell::open_project(&image_to_text(&disk), SIZE).expect("open with authored fallback");
    let fallback = viewer.opening_state();
    let fallback = fallback.as_object().expect("fallback state");
    assert!(failed(fallback));
    assert_eq!(fallback["piece_list"], Value::List(Vec::new()));
    assert!(fallback.contains_key("authored_draft"));

    let edit = act(&mut viewer, r#"{"do":"change","token":"w","um":110000}"#);
    assert!(!failed(&edit), "{}", status(&edit));
    assert_eq!(edit["revision"].as_text(), Some("2"));
    assert_eq!(edit["piece_count"], Value::Int(1));
    let ready = viewer.opening_state();
    let ready = ready.as_object().expect("repaired state");
    let pieces = ready["piece_list"].as_list().expect("current pieces");
    assert_eq!(pieces.len(), 1);
    let panel = pieces[0].as_object().expect("repaired panel");
    assert_eq!(panel["name"].as_text(), Some("panel"));
    assert_eq!(
        panel["cut_copies"]
            .as_list()
            .expect("physical copies")
            .len(),
        2
    );
    assert!(!ready.contains_key("authored_draft"));
}

#[test]
fn an_undrafted_project_opens_with_its_revision_and_a_diagnostic() {
    let session = parse(SKIRT).expect("valid fixture");
    let mut fields = session.as_object().expect("a session").clone();
    fields.insert(
        "steps".to_owned(),
        Value::List(vec![parse(r#"{"do":"save"}"#).expect("a save step")]),
    );
    let mut repository = MemoryRepository::new();
    replay(&Value::Object(fields), &mut repository).expect("save an undrafted project");
    let viewer =
        Shell::open_project(&image_to_text(&repository), SIZE).expect("open the saved inputs");
    let state = viewer.opening_state();
    let state = state.as_object().expect("a viewport state");
    assert_eq!(state["revision"].as_text(), Some("0"));
    assert_eq!(state["piece_count"], Value::Int(0));
    assert_eq!(state["piece_list"], Value::List(Vec::new()));
    assert!(!state.contains_key("authored_draft"));
    assert!(failed(state));
    assert!(status(state).starts_with("Drawing unavailable."));
}

#[test]
fn reading_a_private_edition_preserves_exact_display_numbers_and_saved_bytes() {
    let setup = parse(
        r#"{"profile_id":"cutting-room","content_version":"1.0.0","vendor":"Example","product":"CAD","receiver_version":"13.x","answers":{"units":"mm","dxf_version_target":"r12","cut_sew_swap":false,"seam_allowance_policy":null}}"#,
    )
    .expect("guided answers");
    let mut edition = sc_cli::profile_setup::preview(&setup)
        .expect("checked edition")
        .to_value();
    let Value::Object(fields) = &mut edition else {
        panic!("profile fields");
    };
    let Some(Value::List(parameters)) = fields.get_mut("parameters") else {
        panic!("profile parameters");
    };
    parameters.push(
        parse(r#"{"name":"max_cutting_width_mm","type":"f32","state":"known","value":9007199254740993}"#)
            .expect("exact width"),
    );

    let mut shell = open();
    let path = shell
        .save_factory_profile(edition)
        .expect("save the edition");
    let image = shell.save_project_image().expect("project image");
    let recording = shell.recording();
    let inventory = shell.list_profile_editions().expect("discover editions");
    let rows = inventory.as_object().expect("inventory fields")["editions"]
        .as_list()
        .expect("edition list");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].as_object().expect("edition row")["path"].as_text(),
        Some(path.as_str())
    );
    let review = shell
        .read_profile_edition("cutting-room", "1.0.0")
        .expect("read exact edition");
    let width = |profile: &Value| {
        profile.as_object().expect("edition")["parameters"]
            .as_list()
            .expect("parameters")
            .last()
            .expect("exact width")
            .as_object()
            .expect("width fields")["value"]
            .clone()
    };
    assert_eq!(width(&review), Value::Text("9007199254740993".to_owned()));
    assert_eq!(shell.recording(), recording);
    assert_eq!(
        shell.save_project_image().expect("image after browsing"),
        image
    );
    let repository = image_from_text(&image).expect("saved image");
    let stored = file_of(&repository, &path);
    let stored =
        parse(std::str::from_utf8(&stored).expect("profile text")).expect("stored edition");
    assert_eq!(width(&stored), Value::Int(9_007_199_254_740_993));

    let before_preview = shell.recording();
    let proposal = shell
        .preview_profile_parameter(
            br#"{"profile_id":"cutting-room","content_version":"1.0.0","next_content_version":"1.1.0","parameter":{"name":"max_cutting_width_mm","type":"f32","state":"known","value":"9007199254740995"}}"#,
        )
        .expect("preview the exact width");
    let fields = proposal.as_object().expect("preview fields");
    let review = fields["review"].as_text().expect("review token");
    assert_eq!(
        width(&fields["profile"]),
        Value::Text("9007199254740995".to_owned())
    );
    assert_eq!(shell.recording(), before_preview);
    let revised_path = shell
        .save_reviewed_profile_parameter(review)
        .expect("save the reviewed edition");
    let mut replayed = MemoryRepository::new();
    replay(&shell.recording(), &mut replayed).expect("replay both saves");
    assert_eq!(file_of(&replayed, &path), file_of(&repository, &path));
    let revised_bytes = file_of(&replayed, &revised_path);
    assert_eq!(sc_store::sha256_hex(&revised_bytes), review);
    let revised = parse(std::str::from_utf8(&revised_bytes).expect("revised profile text"))
        .expect("replayed edition");
    assert_eq!(width(&revised), Value::Int(9_007_199_254_740_995));
}

#[test]
fn a_browser_export_exposes_the_current_companion_when_the_writer_makes_one() {
    let mut shell = open();
    let dxf = act(
        &mut shell,
        r#"{"do":"export_pattern","format":"dxf","semantics":"cut_as_1","path":"exports/browser.dxf"}"#,
    );
    assert!(!failed(&dxf));
    let record = dxf["file"].as_object().expect("file")["record"]
        .as_object()
        .expect("companion");
    let path = record["path"].as_text().expect("record path");
    assert_eq!(path, "exports/browser.dxf.record.json");
    let mut disk = MemoryRepository::new();
    replay(&shell.recording(), &mut disk).expect("replay the export");
    assert_eq!(
        hex(record["hex"].as_text().expect("record bytes")),
        file_of(&disk, path)
    );

    let canonical = act(
        &mut shell,
        r#"{"do":"export_pattern","format":"canonical","path":"exports/browser.dxf"}"#,
    );
    assert!(!failed(&canonical));
    assert!(!canonical["file"]
        .as_object()
        .expect("file")
        .contains_key("record"));
}

#[test]
fn graded_downloads_match_the_complete_saved_file_sets() {
    let mut shell = open();
    let sample = shell.state();
    let sample = sample.as_object().expect("sample state");
    let mut downloads = BTreeMap::new();
    for (mode, suffixes) in [
        (
            "base_plus_rules",
            &[".dxf", ".dxf.record.json", ".rul", ".rul.record.json"][..],
        ),
        (
            "embedded_rules",
            &[".dxf", ".dxf.record.json", ".rul", ".rul.record.json"][..],
        ),
        ("all_contours", &[".dxf", ".dxf.record.json"][..]),
    ] {
        let output = act(
            &mut shell,
            &format!(
                r#"{{"do":"export_graded","mode":"{mode}","semantics":"sew_as_1","path":"exports/{mode}"}}"#
            ),
        );
        assert!(!failed(&output), "{}", status(&output));
        assert!(!output.contains_key("file"));
        assert_eq!(output["lines"], sample["lines"]);
        assert_eq!(output["revision"], sample["revision"]);
        let files = output["files"].as_list().expect("exported files");
        assert_eq!(files.len(), suffixes.len());
        for (file, suffix) in files.iter().zip(suffixes) {
            let file = file.as_object().expect("file download");
            let path = format!("exports/{mode}{suffix}");
            assert_eq!(file["path"].as_text(), Some(path.as_str()));
            let bytes = hex(file["hex"].as_text().expect("download bytes"));
            assert_eq!(
                file["sha256"].as_text(),
                Some(sc_store::sha256_hex(&bytes).as_str())
            );
            downloads.insert(path, bytes);
        }
    }

    let denied = act(
        &mut shell,
        r#"{"do":"export_graded","mode":"all_contours","semantics":"cut_as_1","path":"exports/refused"}"#,
    );
    assert!(failed(&denied));
    assert!(status(&denied).contains("sew_as_1"));
    assert!(!denied.contains_key("files"));
    let saved =
        image_from_text(&shell.save_project_image().expect("saved image")).expect("project files");
    let mut replayed = MemoryRepository::new();
    replay(&shell.recording(), &mut replayed).expect("replay the session");
    for (path, bytes) in downloads {
        assert_eq!(file_of(&saved, &path), bytes);
        assert_eq!(file_of(&replayed, &path), bytes);
    }
}

#[test]
fn regenerating_from_the_shell_matches_the_session_and_preserves_the_sample() {
    let mut shell = open();
    let image = shell.save_project_image().expect("save the sample");
    let before = shell.state();
    let report = shell.regenerate_sizes().expect("regenerate the skirt");
    let report = report.as_object().expect("a report");
    assert_eq!(
        report["revision"],
        before.as_object().expect("state")["revision"]
    );
    let transcript = replay(&shell.recording(), MemoryRepository::new()).expect("replay the shell");
    let record = transcript
        .as_list()
        .expect("records")
        .last()
        .expect("last step");
    let record = record.as_object().expect("record");
    assert_eq!(record["do"].as_text(), Some("regenerate"));
    let full = record["result"]
        .as_object()
        .expect("full regeneration report");
    let previews = report["sizes"].as_list().expect("size previews");
    let reports = full["sizes"].as_list().expect("size reports");
    assert_eq!(previews.len(), reports.len());
    let mut order = Vec::new();
    for (size, detailed) in previews.iter().zip(reports) {
        let size = size.as_object().expect("size preview");
        let detailed = detailed.as_object().expect("size report");
        order.push(size["size"].as_text().expect("size name"));
        assert_eq!(size["size"], detailed["size"]);
        assert_eq!(size["canonical_sha256"], detailed["canonical_sha256"]);
        let findings = size["seams"].as_list().expect("seam previews");
        let walked = detailed["walk"].as_list().expect("seam walks");
        assert_eq!(findings.len(), walked.len());
        for (finding, walk) in findings.iter().zip(walked) {
            let finding = finding.as_object().expect("seam preview");
            let walk = walk.as_object().expect("seam walk");
            assert_eq!(finding["seam"], walk["seam"]);
            assert_eq!(finding["finding"], walk["finding"]);
        }
    }
    assert_eq!(order, ["XS", "S", "M", "L", "XL"]);
    let after = shell.state();
    for field in ["revision", "piece_count", "lines", "labels", "inputs"] {
        assert_eq!(
            before.as_object().expect("state")[field],
            after.as_object().expect("state")[field]
        );
    }
    assert_eq!(shell.save_project_image().expect("save again"), image);
}

#[test]
fn grading_in_the_shell_preserves_the_sample_and_reports_the_path_differences() {
    let mut shell = open();
    let image = shell.save_project_image().expect("save the sample");
    let before = shell.state();
    let report = shell.grade_sizes().expect("grade the skirt");
    let report = report.as_object().expect("a report");
    let comparison = report["equivalence"].as_object().expect("comparison");
    assert_eq!(comparison["provenance"].as_text(), Some("regenerations"));
    assert_eq!(comparison["compared"].as_int(), Some(275));
    let findings = comparison["findings"].as_list().expect("findings");
    assert_eq!(findings.len(), 16);
    let first = findings[0].as_object().expect("first finding");
    assert_eq!(first["size"].as_text(), Some("XS"));
    assert_eq!(first["quantity"].as_text(), Some("seam waist_back_left"));
    assert_eq!(first["difference_um"].as_text(), Some("-779"));
    let after = shell.state();
    for field in ["revision", "piece_count", "lines", "labels", "inputs"] {
        assert_eq!(
            before.as_object().expect("state")[field],
            after.as_object().expect("state")[field]
        );
    }
    assert_eq!(shell.save_project_image().expect("save again"), image);
}

#[test]
fn the_shell_checks_both_ends_and_names_its_own_rule_reader() {
    let mut shell = open();
    let image = shell.save_project_image().expect("save the sample");
    let report = shell.check_extreme_sizes().expect("check both ends");
    let report = report.as_object().expect("a report");
    assert_eq!(
        report["through"].as_text(),
        Some("a .rul file, read back by this project's own engine")
    );
    let checks = report["checks"].as_list().expect("size checks");
    assert_eq!(checks.len(), 18);
    let failures: Vec<_> = checks
        .iter()
        .map(|check| check.as_object().expect("check fields"))
        .filter(|check| check["verdict"].as_text() == Some("fails"))
        .map(|check| (check["size"].as_text(), check["check"].as_text()))
        .collect();
    assert_eq!(
        failures,
        [
            (Some("XS"), Some("seam_differential_against_ease")),
            (Some("XL"), Some("seam_differential_against_ease")),
        ]
    );
    assert_eq!(shell.save_project_image().expect("save again"), image);
}

#[test]
fn the_book_and_the_shell_name_every_step_a_session_can_take() {
    let mut named: Vec<&str> = COVERAGE.iter().map(|(step, _)| *step).collect();
    let mut steps: Vec<&str> = STEPS.to_vec();
    named.sort_unstable();
    steps.sort_unstable();
    assert_eq!(named, steps, "a new step must say how the shell reaches it");
    for (step, how) in COVERAGE {
        let row = format!("| `{step}` | {how} |");
        assert!(CHAPTER.contains(&row), "the chapter has no row {row}");
    }
}

#[test]
fn every_step_the_list_names_is_one_the_session_knows_and_no_other() {
    for step in STEPS {
        let text = format!("{{\"format\":1,\"design\":\"01ARZ3NDEKTSV4RRFFQ69G5FAV\",\"inputs\":[],\"recipe\":\"\",\"steps\":[{{\"do\":\"{step}\"}}]}}");
        if let Err(failure) = replay(&parse(&text).expect("valid"), MemoryRepository::new()) {
            let value = failure.to_value();
            let message = value.as_object().expect("a diagnostic")["message"]
                .as_text()
                .expect("text")
                .to_owned();
            assert!(!message.contains("no step is named"), "{step}: {message}");
        }
    }
    let unknown = r#"{"format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV","inputs":[],"recipe":"","steps":[{"do":"nonsense"}]}"#;
    let failure = replay(&parse(unknown).expect("valid"), MemoryRepository::new())
        .expect_err("refused")
        .to_value();
    assert!(failure.as_object().expect("a diagnostic")["message"]
        .as_text()
        .expect("text")
        .contains("no step is named"));
}

#[test]
fn opening_draws_all_five_pieces_inside_the_canvas() {
    let shell = open();
    let state = shell.state();
    let state = state.as_object().expect("a state");
    let pieces = cuts(state);
    assert_eq!(pieces.len(), 5);
    for piece in &pieces {
        for (x, y) in piece {
            assert!(
                (0.0..=SIZE.0 as f64).contains(x) && (0.0..=SIZE.1 as f64).contains(y),
                "({x}, {y})"
            );
        }
    }
    assert!(state["labels"].as_list().expect("labels").len() >= 5);
    let kinds: Vec<&str> = state["lines"]
        .as_list()
        .expect("lines")
        .iter()
        .map(|line| {
            line.as_object().expect("a line")["kind"]
                .as_text()
                .expect("text")
        })
        .collect();
    for kind in ["cut", "sew", "grain", "internal", "notch"] {
        assert!(kinds.contains(&kind), "{kind}");
    }
}

#[test]
fn a_session_with_no_draft_step_is_refused_by_name() {
    let reason = Shell::open(
        r#"{"format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV","inputs":[],"recipe":"","steps":[]}"#,
        SIZE,
    )
    .expect_err("nothing to draw");
    assert!(reason.contains("draft"), "{reason}");
}

#[test]
fn what_the_shell_did_replays_through_the_command_line_to_identical_files() {
    let mut shell = open();
    for action in [
        r#"{"do":"change","token":"hip_girth","um":1000000}"#,
        r#"{"do":"change","token":"waist_to_hem","um":650000}"#,
        r#"{"do":"undo"}"#,
        r#"{"do":"redo"}"#,
        r#"{"do":"change","token":"sa_hem","um":40000}"#,
        r#"{"do":"undo"}"#,
    ] {
        let state = act(&mut shell, action);
        assert!(!failed(&state), "{action}: {}", status(&state));
    }
    // Looking around, between edits, adds nothing to what is replayed.
    let before = shell.recording();
    act(&mut shell, r#"{"do":"zoom","closer":true,"x":300,"y":200}"#);
    act(&mut shell, r#"{"do":"pan","x":40,"y":-30}"#);
    act(&mut shell, r#"{"do":"pick","x":300,"y":200}"#);
    act(&mut shell, r#"{"do":"fit"}"#);
    assert_eq!(shell.recording(), before);
    let canonical = act(
        &mut shell,
        r#"{"do":"export_pattern","format":"canonical","path":"exports/shell.json"}"#,
    );
    let dxf = act(
        &mut shell,
        r#"{"do":"export_pattern","format":"dxf","semantics":"cut_as_1","path":"exports/shell.dxf"}"#,
    );
    let pdf = act(
        &mut shell,
        r#"{"do":"export_pattern","format":"pdf","layout":"a4_tiled","path":"exports/shell.pdf"}"#,
    );

    let mut disk = MemoryRepository::new();
    let transcript =
        replay(&shell.recording(), &mut disk).unwrap_or_else(|failure| panic!("{failure:?}"));
    let last = transcript
        .as_list()
        .expect("a transcript")
        .last()
        .expect("a step")
        .as_object()
        .expect("a record")
        .clone();
    assert_eq!(
        last["revision"],
        shell.state().as_object().expect("a state")["revision"]
    );
    for (state, name) in [
        (&canonical, "exports/shell.json"),
        (&dxf, "exports/shell.dxf"),
        (&pdf, "exports/shell.pdf"),
    ] {
        let file = state["file"].as_object().expect("a file");
        assert_eq!(file["path"].as_text(), Some(name));
        assert_eq!(
            hex(file["hex"].as_text().expect("hex")),
            file_of(&disk, name),
            "{name}"
        );
    }
    let drafted = sc_artifacts::from_canonical_text(
        &String::from_utf8(file_of(&disk, "exports/shell.json")).expect("text"),
    )
    .expect("reads");
    let front = drafted
        .pieces
        .iter()
        .find(|piece| piece.name == "skirt_front")
        .expect("the front");
    let lowest = front.cut.iter().map(|at| at.y()).min().expect("points");
    assert_eq!(
        lowest, -680_000,
        "the length change was kept and the hem allowance change undone"
    );
}

#[test]
fn an_edit_the_draft_cannot_draw_is_taken_back_through_the_bus_and_says_why() {
    let mut shell = open();
    let start = shell.state();
    let state = act(
        &mut shell,
        r#"{"do":"change","token":"sa_side","um":-10000}"#,
    );
    assert!(failed(&state));
    assert!(
        status(&state).contains("negative allowance"),
        "{}",
        status(&state)
    );
    assert_eq!(input(&state, "sa_side"), 10_000);
    assert_eq!(
        state["lines"],
        start.as_object().expect("a state")["lines"],
        "the drawing is the one before"
    );
    // A bad edit taken back is still a session the program can replay, and it can be redone only as what it was.
    replay(&shell.recording(), MemoryRepository::new())
        .unwrap_or_else(|failure| panic!("{failure:?}"));
    // An unknown name is the bus's refusal, unrecorded.
    let steps = state["steps"].clone();
    let state = act(&mut shell, r#"{"do":"change","token":"nonsense","um":1}"#);
    assert!(failed(&state));
    assert_eq!(state["steps"], steps);
}

#[test]
fn undo_and_redo_say_when_there_is_nothing_to_do() {
    let mut shell = open();
    let state = act(&mut shell, r#"{"do":"undo"}"#);
    assert!(failed(&state));
    assert_eq!(state["can_undo"], Value::Bool(false));
    let state = act(
        &mut shell,
        r#"{"do":"change","token":"zip_len","um":190000}"#,
    );
    assert_eq!(state["can_undo"], Value::Bool(true));
    let state = act(&mut shell, r#"{"do":"undo"}"#);
    assert_eq!(state["can_redo"], Value::Bool(true));
    assert_eq!(input(&state, "zip_len"), 180_000);
    let state = act(&mut shell, r#"{"do":"redo"}"#);
    assert_eq!(input(&state, "zip_len"), 190_000);
}

#[test]
fn saving_and_reopening_returns_the_values_and_the_drawing() {
    let mut shell = open();
    act(
        &mut shell,
        r#"{"do":"change","token":"hip_girth","um":1000000}"#,
    );
    let saved = act(&mut shell, r#"{"do":"save"}"#);
    assert!(!failed(&saved), "{}", status(&saved));
    act(
        &mut shell,
        r#"{"do":"change","token":"hip_girth","um":900000}"#,
    );
    let state = act(&mut shell, r#"{"do":"reopen"}"#);
    assert!(!failed(&state), "{}", status(&state));
    assert_eq!(input(&state, "hip_girth"), 1_000_000);
    assert_eq!(state["lines"], saved["lines"]);
}

#[test]
fn zooming_keeps_the_point_under_the_cursor_and_zooming_back_returns_exactly() {
    let mut shell = open();
    let start = shell.state().as_object().expect("a state").clone();
    let (x, y) = (500, 300);
    // A point of the drawing near the cursor, which must stay put relative to it.
    let near = cuts(&start)[0][0];
    let scale_before = {
        let (a, b) = (cuts(&start)[0][0], cuts(&start)[0][1]);
        (b.0 - a.0).hypot(b.1 - a.1)
    };
    act(
        &mut shell,
        &format!(r#"{{"do":"zoom","closer":true,"x":{x},"y":{y}}}"#),
    );
    let closer = shell.state().as_object().expect("a state").clone();
    let moved = cuts(&closer)[0][0];
    let scale_after = {
        let (a, b) = (cuts(&closer)[0][0], cuts(&closer)[0][1]);
        (b.0 - a.0).hypot(b.1 - a.1)
    };
    let factor = scale_after / scale_before;
    assert!(factor > 1.0);
    let expected = (
        x as f64 + (near.0 - x as f64) * factor,
        y as f64 + (near.1 - y as f64) * factor,
    );
    assert!(
        (moved.0 - expected.0).abs() < 0.01 && (moved.1 - expected.1).abs() < 0.01,
        "{moved:?} against {expected:?}"
    );
    let back = act(
        &mut shell,
        &format!(r#"{{"do":"zoom","closer":false,"x":{x},"y":{y}}}"#),
    );
    assert_eq!(back["lines"], start["lines"], "exactly, with no drift");
    // Down to the bottom of the ladder and up the same way, from anywhere, returns too.
    for _ in 0..200 {
        act(&mut shell, r#"{"do":"zoom","closer":true,"x":37,"y":911}"#);
    }
    act(&mut shell, r#"{"do":"pan","x":12345,"y":-54321}"#);
    act(&mut shell, r#"{"do":"pan","x":-12345,"y":54321}"#);
    for _ in 0..26 {
        act(&mut shell, r#"{"do":"zoom","closer":false,"x":37,"y":911}"#);
    }
    let bottom = act(&mut shell, r#"{"do":"fit"}"#);
    assert_eq!(
        bottom["lines"], start["lines"],
        "fit is the same view however it got here"
    );
}

#[test]
fn panning_moves_every_line_by_exactly_the_drag() {
    let mut shell = open();
    let start = shell.state().as_object().expect("a state").clone();
    let moved = act(&mut shell, r#"{"do":"pan","x":-120,"y":75}"#);
    for (a, b) in cuts(&start)
        .iter()
        .flatten()
        .zip(cuts(&moved).iter().flatten())
    {
        assert!(
            (b.0 - a.0 - 120.0).abs() < 0.01 && (b.1 - a.1 + 75.0).abs() < 0.01,
            "{a:?} to {b:?}"
        );
    }
}

#[test]
fn a_click_on_an_edge_picks_that_edge_at_every_zoom_and_a_click_on_nothing_picks_nothing() {
    let mut shell = open();
    let names = [
        "skirt_back_left",
        "skirt_back_right",
        "skirt_front",
        "waistband",
        "waistband_interfacing",
    ];
    for zooms in 0..4 {
        let state = shell.state().as_object().expect("a state").clone();
        for (at, piece) in cuts(&state).iter().enumerate() {
            // The longest edge of each piece, so the middle of it is well clear of its neighbours.
            let longest = (0..piece.len() - 1)
                .max_by(|a, b| {
                    let length =
                        |i: usize| (piece[i + 1].0 - piece[i].0).hypot(piece[i + 1].1 - piece[i].1);
                    length(*a).total_cmp(&length(*b))
                })
                .expect("edges");
            let (x, y) = (
                (piece[longest].0 + piece[longest + 1].0) / 2.0,
                (piece[longest].1 + piece[longest + 1].1) / 2.0,
            );
            let picked = act(
                &mut shell,
                &format!(
                    r#"{{"do":"pick","x":{},"y":{}}}"#,
                    x.round() as i64,
                    y.round() as i64
                ),
            );
            let selected = picked["selected"]
                .as_object()
                .unwrap_or_else(|| panic!("zoom {zooms}, {}: nothing at ({x}, {y})", names[at]));
            assert_eq!(selected["piece"].as_text(), Some(names[at]));
            assert_eq!(
                selected["edge"].as_int(),
                Some(longest as i64),
                "zoom {zooms}, {}",
                names[at]
            );
        }
        act(&mut shell, r#"{"do":"zoom","closer":true,"x":100,"y":100}"#);
    }
    let mut shell = open();
    let far = act(&mut shell, r#"{"do":"pick","x":1399,"y":899}"#);
    assert_eq!(far["selected"], Value::Null);
    assert_eq!(status(&far), "nothing there");
}

#[test]
fn point_selection_refuses_unrepresentable_screen_reach() {
    let mut shell = open();
    act(&mut shell, r#"{"do":"pan","x":-9223372036854775807,"y":0}"#);
    for action in ["pick", "snap"] {
        let failed = act(
            &mut shell,
            &format!(r#"{{"do":"{action}","x":9223372036854775807,"y":200}}"#),
        );
        assert_eq!(failed["failed"], Value::Bool(true));
        assert_eq!(failed["selected"], Value::Null);
        assert_eq!(
            status(&failed),
            "this coordinate is too large to hold exactly"
        );
    }
}

#[test]
fn a_snap_near_a_cut_vertex_marks_its_exact_position() {
    let mut shell = open();
    let state = shell.state().as_object().expect("a state").clone();
    let front = &cuts(&state)[2];
    let outline = &front[..front.len() - 1];
    let (vertex, &(x, y)) = outline
        .iter()
        .enumerate()
        .find(|&(index, &(x, y))| {
            outline
                .iter()
                .enumerate()
                .all(|(other, &(u, v))| other == index || (x - u).hypot(y - v) > 10.0)
        })
        .expect("an isolated cut vertex");
    let snapped = act(
        &mut shell,
        &format!(
            r#"{{"do":"snap","x":{},"y":{}}}"#,
            x.round() as i64 + 2,
            y.round() as i64
        ),
    );
    let selected = snapped["selected"].as_object().expect("a cut vertex");
    assert_eq!(selected["piece"].as_text(), Some("skirt_front"));
    assert_eq!(selected["kind"].as_text(), Some("vertex"));
    assert_eq!(selected["vertex"].as_int(), Some(vertex as i64));
    assert!(!selected.contains_key("length_mm"));
    assert_eq!(
        selected["points"].as_list().expect("coordinates"),
        [
            Value::Int((x * PIXEL_UNITS as f64).round() as i64),
            Value::Int((y * PIXEL_UNITS as f64).round() as i64),
        ]
    );
    let far = act(&mut shell, r#"{"do":"snap","x":1399,"y":899}"#);
    assert_eq!(far["selected"], Value::Null);
}

#[test]
fn a_picked_edge_measures_true_at_any_zoom() {
    // The front's side seam from hem to hip is one straight edge: the book's 42.107 cm, on the net line, and on the cut line a little longer.
    let mut shell = open();
    for _ in 0..3 {
        let state = shell.state().as_object().expect("a state").clone();
        let front = &cuts(&state)[2];
        let longest = (0..front.len() - 1)
            .max_by(|a, b| {
                let length =
                    |i: usize| (front[i + 1].0 - front[i].0).hypot(front[i + 1].1 - front[i].1);
                length(*a).total_cmp(&length(*b))
            })
            .expect("edges");
        let (x, y) = (
            (front[longest].0 + front[longest + 1].0) / 2.0,
            (front[longest].1 + front[longest + 1].1) / 2.0,
        );
        let picked = act(
            &mut shell,
            &format!(
                r#"{{"do":"pick","x":{},"y":{}}}"#,
                x.round() as i64,
                y.round() as i64
            ),
        );
        let selected = picked["selected"].as_object().expect("an edge");
        // The longest cut edge is the fold on CF: hem allowance to waist allowance.
        assert_eq!(selected["length_um"].as_int(), Some(660_000));
        assert_eq!(selected["length_mm"].as_text(), Some("660.000"));
        assert_eq!(selected["length_display"].as_text(), Some("660.000 mm"));
        act(&mut shell, r#"{"do":"zoom","closer":true,"x":100,"y":100}"#);
    }

    let before = shell.state().as_object().expect("a state").clone();
    let recording = shell.recording();
    for (unit, display) in [
        ("cm", "66.0000 cm"),
        ("in", "25.98425 in"),
        ("mm", "660.000 mm"),
    ] {
        let changed = act(
            &mut shell,
            &format!(r#"{{"do":"set_measurement_unit","unit":"{unit}"}}"#),
        );
        let selected = changed["selected"].as_object().expect("the same edge");
        assert_eq!(changed["measurement_unit"].as_text(), Some(unit));
        assert_eq!(selected["length_display"].as_text(), Some(display));
        assert_eq!(selected["length_um"].as_int(), Some(660_000));
        assert_eq!(changed["revision"], before["revision"]);
        assert_eq!(changed["lines"], before["lines"]);
        assert_eq!(shell.recording(), recording);
    }
    let refused = act(&mut shell, r#"{"do":"set_measurement_unit","unit":"px"}"#);
    assert!(failed(&refused));
    assert_eq!(refused["measurement_unit"].as_text(), Some("mm"));
}

#[test]
fn a_session_cannot_export_a_drawing_the_design_has_moved_on_from() {
    let mut session = parse(SKIRT).expect("valid");
    let Value::Object(fields) = &mut session else {
        panic!("an object")
    };
    let Some(Value::List(steps)) = fields.get_mut("steps") else {
        panic!("a list")
    };
    let at = steps
        .iter()
        .position(|step| {
            step.as_object().expect("a step")["do"].as_text() == Some("export_pattern")
        })
        .expect("an export");
    let change = parse(r#"{"do":"change","token":"hip_girth","um":1000000}"#).expect("valid");
    steps.insert(at, change);
    let failure = replay(&session, MemoryRepository::new())
        .expect_err("the drawing is stale")
        .to_value();
    let message = failure.as_object().expect("a diagnostic")["message"]
        .as_text()
        .expect("text")
        .to_owned();
    assert!(message.contains("needs a draft first"), "{message}");
}

#[test]
fn nonsense_from_a_page_is_a_status_and_nothing_else() {
    let mut shell = open();
    let before = shell.recording();
    for action in [
        "not json",
        "[]",
        r#"{"do":"nonsense"}"#,
        r#"{"do":"pick"}"#,
        r#"{"do":"zoom"}"#,
    ] {
        let state = act(&mut shell, action);
        assert!(state.contains_key("lines"), "{action}");
    }
    assert_eq!(shell.recording(), before);
}
