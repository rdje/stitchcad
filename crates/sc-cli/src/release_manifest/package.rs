//! Seal a checked release and stage its exact members as one immutable candidate.
use super::{object, text, ProductionCheck};
use sc_artifacts::Pattern;
use sc_profiles::Refusal;
use sc_store::{FilePath, Project, Value};
use std::collections::{BTreeMap, BTreeSet};

const CANDIDATES: &str = "release-candidates";
const MANIFEST: &str = "manifest.json";

pub(crate) fn candidate_path(path: &FilePath) -> bool {
    path.as_str()
        .split('/')
        .next()
        .is_some_and(|part| part.eq_ignore_ascii_case(CANDIDATES))
}

pub(crate) fn check_candidate(
    drawing: &Pattern,
    checked: &ProductionCheck,
    manifest: &Value,
) -> Result<(), Refusal> {
    let incomplete = |field, message| refusal("release_incomplete", field, message);
    let assumptions = member(manifest, &["unresolved_assumptions"])
        .and_then(Value::as_list)
        .ok_or_else(|| {
            incomplete(
                "unresolved_assumptions",
                "the manifest needs its policy decisions".to_owned(),
            )
        })?;
    let blockers: Vec<_> = assumptions
        .iter()
        .filter(|assumption| {
            member(assumption, &["disposition"])
                .or_else(|| member(assumption, &["decision", "disposition"]))
                .and_then(Value::as_text)
                != Some("badge")
        })
        .map(|assumption| {
            member(assumption, &["field"])
                .and_then(Value::as_text)
                .unwrap_or("unresolved_assumptions")
        })
        .collect();
    if !blockers.is_empty() {
        return Err(incomplete(
            "unresolved_assumptions",
            format!("resolve the required sources for {}", blockers.join(", ")),
        ));
    }
    let target = checked.policy.get("target").and_then(Value::as_text);
    let axes = checked.policy.get("axes").and_then(Value::as_object);
    let (allowances_included, allowance_field) = if target == Some(sc_artifacts::TARGET) {
        (
            axes.and_then(|axes| axes.get("seam_allowance_policy"))
                .and_then(Value::as_text)
                == Some("included_in_contour"),
            "engine_and_exporter_config.exporter.axes.seam_allowance_policy",
        )
    } else {
        (
            checked
                .policy
                .get("seam_allowance")
                .is_none_or(|value| value.as_text() == Some("included_in_contour")),
            "engine_and_exporter_config.exporter.seam_allowance",
        )
    };
    if !allowances_included {
        return Err(incomplete(
            allowance_field,
            "package preparation needs full cut contours with their allowances".to_owned(),
        ));
    }
    if target == Some(sc_artifacts::TARGET)
        && axes
            .and_then(|axes| axes.get("cut_sew_swap"))
            .and_then(Value::as_text)
            != Some("cut_as_1")
    {
        return Err(incomplete(
            "engine_and_exporter_config.exporter.axes.cut_sew_swap",
            "a named DXF package needs full cut contours on the CUT layer".to_owned(),
        ));
    }
    let cut_pieces = member(manifest, &["sizes_and_pieces", "cut_plan", "pieces"])
        .and_then(Value::as_object)
        .ok_or_else(|| {
            incomplete(
                "sizes_and_pieces.cut_plan",
                "give the checked cut instructions for each piece".to_owned(),
            )
        })?;
    for (name, instructions) in cut_pieces {
        if member(instructions, &["cut_on_fold"]) != Some(&Value::Bool(false)) {
            return Err(incomplete(
                "sizes_and_pieces.cut_plan",
                format!("the package needs a cut path that preserves {name}'s fold instruction"),
            ));
        }
    }
    let notions =
        member(manifest, &["sizes_and_pieces", "notions", "items"]).and_then(Value::as_object);
    if !notions.is_some_and(BTreeMap::is_empty) {
        return Err(incomplete("sizes_and_pieces.notions", "package preparation needs an explicit empty hardware inventory until the target carries the declared placements".to_owned()));
    }
    let printable = |label: &str| {
        label
            .chars()
            .all(|character| character.is_ascii() && !character.is_control())
    };
    if !printable(&drawing.style)
        || drawing.pieces.iter().any(|piece| {
            !printable(&piece.name)
                || !printable(&piece.size)
                || piece.labels.iter().any(|label| !printable(&label.text))
        })
    {
        return Err(incomplete(
            "engine_and_exporter_config.exporter",
            "package output requires printable ASCII piece labels".to_owned(),
        ));
    }
    Ok(())
}

pub(crate) fn stage_candidate(
    base: &mut Project,
    checked: ProductionCheck,
    replayed: &ProductionCheck,
    mut manifest: Value,
) -> Result<Value, Refusal> {
    if checked.members != replayed.members {
        let changed: BTreeSet<_> = checked
            .members
            .keys()
            .chain(replayed.members.keys())
            .filter(|name| checked.members.get(*name) != replayed.members.get(*name))
            .map(String::as_str)
            .collect();
        return Err(refusal(
            "release_replay_mismatch",
            "artifact_hashes",
            format!(
                "production renders differ for {}",
                changed.into_iter().collect::<Vec<_>>().join(", ")
            ),
        ));
    }
    let Value::Object(ref mut fields) = manifest else {
        return Err(refusal(
            "release_incomplete",
            "manifest",
            "the candidate needs its manifest object".to_owned(),
        ));
    };
    fields.insert(
        "validation_results".to_owned(),
        object([
            ("artifact_policy", text("passed")),
            ("package_completeness", text("passed")),
            ("deterministic_replay", text("matched")),
            (
                "earned_states",
                Value::List(vec![text("generated"), text("internally checked")]),
            ),
        ]),
    );
    let manifest = manifest.to_text();
    let digest = sc_store::sha256_hex(manifest.as_bytes());
    let package = format!("{CANDIDATES}/{digest}");
    let stage_failed = |message| refusal("release_package_conflict", "artifact_hashes", message);
    let path = |name: &str| {
        FilePath::new(&format!("{package}/{name}")).map_err(|error| stage_failed(error.to_string()))
    };
    let manifest_path = path(MANIFEST)?;
    let mut files = BTreeMap::new();
    for (name, bytes) in checked.members {
        files.insert(path(name.as_str())?, bytes);
    }
    files.insert(manifest_path.clone(), manifest.into_bytes());
    let existing: Vec<_> = base
        .files()
        .filter(|(path, _)| {
            if !candidate_path(path) {
                return false;
            }
            let Some((_, rest)) = path.as_str().split_once('/') else {
                return true;
            };
            rest.split('/')
                .next()
                .is_some_and(|part| part.eq_ignore_ascii_case(&digest))
        })
        .collect();
    if existing.is_empty() {
        let mut pending = base.clone();
        for (path, bytes) in files {
            pending
                .set_file(path, bytes)
                .map_err(|error| stage_failed(error.to_string()))?;
        }
        *base = pending;
    } else if existing.len() != files.len()
        || existing
            .iter()
            .any(|(path, bytes)| files.get(*path).map(Vec::as_slice) != Some(*bytes))
    {
        return Err(stage_failed(format!(
            "{package} already contains a different file inventory or contents"
        )));
    }
    Ok(object([
        ("manifest_path", text(manifest_path.as_str())),
        (
            "package_identity",
            object([("algorithm", text("sha256")), ("digest", text(&digest))]),
        ),
        ("approval", text("unapproved")),
    ]))
}

fn member<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter()
        .try_fold(value, |current, key| current.as_object()?.get(*key))
}

fn refusal(code: &'static str, field: &str, message: String) -> Refusal {
    Refusal {
        code,
        field: field.to_owned(),
        message,
    }
}
