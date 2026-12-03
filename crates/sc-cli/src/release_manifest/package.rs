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

pub(crate) fn artifact_requests(
    fields: &BTreeMap<String, Value>,
) -> Result<Vec<&BTreeMap<String, Value>>, Refusal> {
    let Some(value) = fields.get("artifacts") else {
        return Ok(vec![fields]);
    };
    let invalid =
        |field: &str, message: String| refusal("release_artifact_request_invalid", field, message);
    if fields.keys().any(|key| key != "do" && key != "artifacts") {
        return Err(invalid(
            "artifacts",
            "give the target and its settings inside each artifact request".to_owned(),
        ));
    }
    let listed = value
        .as_list()
        .filter(|items| (1..=3).contains(&items.len()))
        .ok_or_else(|| {
            invalid(
                "artifacts",
                "give one to three artifact requests".to_owned(),
            )
        })?;
    let mut targets = BTreeSet::new();
    let mut requests = Vec::with_capacity(listed.len());
    for (index, item) in listed.iter().enumerate() {
        let field = format!("artifacts[{index}]");
        let request = item
            .as_object()
            .ok_or_else(|| invalid(&field, "an artifact request must be an object".to_owned()))?;
        if request.keys().any(|key| {
            !matches!(
                key.as_str(),
                "target" | "roll_width_um" | "layout" | "factory_profile"
            )
        }) {
            return Err(invalid(
                &field,
                "give only the target, its settings and Factory Profile pin".to_owned(),
            ));
        }
        let target = request
            .get("target")
            .and_then(Value::as_text)
            .filter(|target| !target.is_empty())
            .ok_or_else(|| invalid(&field, "give the artifact target".to_owned()))?;
        if !targets.insert(target) {
            return Err(refusal(
                "release_member_collision",
                &field,
                format!("more than one request writes the members for {target}"),
            ));
        }
        requests.push(request);
    }
    Ok(requests)
}

pub(crate) fn check_candidate(
    drawing: &Pattern,
    checked: &ProductionCheck,
    manifest: &Value,
    exporter_index: Option<usize>,
) -> Result<(), Refusal> {
    let incomplete = |field: &str, message: String| refusal("release_incomplete", field, message);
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
    let exporter = exporter_index.map_or_else(
        || "engine_and_exporter_config.exporter".to_owned(),
        |index| format!("engine_and_exporter_config.exporters[{index}]"),
    );
    let (allowances_included, allowance_field) = if target == Some(sc_artifacts::TARGET) {
        (
            axes.and_then(|axes| axes.get("seam_allowance_policy"))
                .and_then(Value::as_text)
                == Some("included_in_contour"),
            "axes.seam_allowance_policy",
        )
    } else {
        (
            checked
                .policy
                .get("seam_allowance")
                .is_none_or(|value| value.as_text() == Some("included_in_contour")),
            "seam_allowance",
        )
    };
    if !allowances_included {
        return Err(incomplete(
            &format!("{exporter}.{allowance_field}"),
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
            &format!("{exporter}.axes.cut_sew_swap"),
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
    let fold_guides = checked
        .policy
        .get("fold_guides_um")
        .and_then(Value::as_object);
    let printed_labels = checked.policy.get("cut_labels").and_then(Value::as_object);
    for (name, instructions) in cut_pieces {
        if target == Some(sc_artifacts::PDF_TARGET)
            && !printed_labels.is_some_and(|labels| labels.contains_key(name))
        {
            return Err(incomplete(
                "sizes_and_pieces.cut_plan",
                format!("the PDF needs the checked label for {name}"),
            ));
        }
        let preserved = match member(instructions, &["cut_on_fold"]) {
            Some(Value::Bool(false)) => true,
            Some(Value::Bool(true)) => {
                target == Some(sc_artifacts::PDF_TARGET)
                    && fold_guides.is_some_and(|guides| guides.contains_key(name))
            }
            _ => false,
        };
        if !preserved {
            return Err(incomplete(
                "sizes_and_pieces.cut_plan",
                format!("the package needs a cut path that preserves {name}'s fold instruction"),
            ));
        }
    }
    let notions = member(manifest, &["sizes_and_pieces", "notions", "items"])
        .and_then(Value::as_object)
        .ok_or_else(|| {
            incomplete(
                "sizes_and_pieces.notions",
                "give the checked hardware inventory".to_owned(),
            )
        })?;
    for (name, notion) in notions {
        let field = match member(notion, &["kind"]).and_then(Value::as_text) {
            Some("centred_zipper") => Some("zipper_openings_um"),
            Some("hook_and_bar") => Some("hook_and_bar_um"),
            _ => None,
        };
        let marks = field
            .and_then(|field| checked.policy.get(field))
            .and_then(Value::as_object);
        if target != Some(sc_artifacts::PDF_TARGET)
            || !marks.is_some_and(|marks| marks.contains_key(name))
        {
            return Err(incomplete(
                "sizes_and_pieces.notions",
                format!("the package needs sewing marks that preserve {name}'s placement"),
            ));
        }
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
                || (target != Some(sc_artifacts::PDF_TARGET)
                    && piece.labels.iter().any(|label| !printable(&label.text)))
        })
    {
        return Err(incomplete(
            &exporter,
            "package output requires printable ASCII piece labels".to_owned(),
        ));
    }
    Ok(())
}

pub(crate) fn retain_verified_members(
    members: &mut BTreeMap<String, Vec<u8>>,
    checked: ProductionCheck,
    replayed: &ProductionCheck,
) -> Result<(), Refusal> {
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
    if let Some(path) = checked
        .members
        .keys()
        .find(|path| members.contains_key(*path))
    {
        return Err(refusal(
            "release_member_collision",
            "artifact_hashes",
            format!("more than one artifact writes {path}"),
        ));
    }
    members.extend(checked.members);
    Ok(())
}

pub(crate) fn stage_candidate(
    base: &mut Project,
    members: BTreeMap<String, Vec<u8>>,
    mut manifest: Value,
) -> Result<Value, Refusal> {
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
    for (name, bytes) in members {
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
