use super::{
    content_version, id_is_good, EvidenceLedger, ParamValue, Profile, Refusal, State,
    EVIDENCE_LEDGER_PATH,
};
use crate::registry::{spec_of, Kind, ACCEPTS};
use sc_store::{parse, sha256_hex, FilePath, ProjectStore, Repository, Value};
use std::collections::BTreeMap;

const PUBLIC_PARAMETERS: [&str; 5] = [
    "cut_sew_swap",
    "dxf_version_target",
    "piece_block_required",
    "spline_policy",
    "units",
];

/// One sanitized share preview and the digest of its canonical payload.
#[derive(Debug)]
pub struct ProfileSharePreview {
    payload: Value,
    digest: String,
}

impl ProfileSharePreview {
    /// SHA-256 of exactly the bytes returned by `canonical_payload`.
    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// The public payload in its canonical form, ready to write as a review candidate.
    #[must_use]
    pub fn canonical_payload(&self) -> String {
        self.payload.to_text()
    }

    /// The preview result, with the public object and its digest as separate fields.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::Object(BTreeMap::from([
            ("public_profile".to_owned(), self.payload),
            ("sha256".to_owned(), Value::Text(self.digest)),
        ]))
    }
}

/// Previews the exact canonical public payload for one saved, private profile edition.
///
/// The payload has registered targets and known interchange settings from a fixed selection.
/// It carries no private identity, free text, measurements, rules, evidence or open values.
/// The digest covers the payload bytes alone. Preview stages no output.
///
/// # Errors
/// A bad pin, absent edition or unreadable profile returns a fixed diagnostic that carries
/// none of the private input.
pub fn preview_profile_share<R: Repository>(
    store: &mut ProjectStore<R>,
    profile_id: &str,
    edition: &str,
) -> Result<ProfileSharePreview, Refusal> {
    let refuse = |code, message: &str| Refusal {
        code,
        field: "factory_profile".to_owned(),
        message: message.to_owned(),
    };
    let invalid_pin = || {
        refuse(
            "profile_share_pin_invalid",
            "give a saved profile identity and exact content version",
        )
    };
    let unreadable = || {
        refuse(
            "profile_share_unavailable",
            "the saved private profile could not be verified",
        )
    };
    let version = content_version(edition).ok_or_else(invalid_pin)?;
    if !id_is_good(profile_id) || version.to_string() != edition {
        return Err(invalid_pin());
    }
    let path = FilePath::new(&format!("profiles/{profile_id}/{edition}.json"))
        .map_err(|_| invalid_pin())?;
    let source = store
        .read_saved_file(&path)
        .map_err(|_| unreadable())?
        .ok_or_else(|| {
            refuse(
                "profile_share_missing",
                "the project has no saved profile at that edition",
            )
        })?;
    let decode = |bytes: &[u8]| {
        let text = std::str::from_utf8(bytes).map_err(|_| unreadable())?;
        parse(text).map_err(|_| unreadable())
    };
    let ledger_path = FilePath::new(EVIDENCE_LEDGER_PATH).map_err(|_| unreadable())?;
    let ledger = match store
        .read_saved_file(&ledger_path)
        .map_err(|_| unreadable())?
    {
        Some(bytes) => EvidenceLedger::read(&decode(&bytes)?).map_err(|_| unreadable())?,
        None => EvidenceLedger::default(),
    };
    let profile =
        Profile::read_with_ledger(&decode(&source)?, &ledger).map_err(|_| unreadable())?;
    if profile.profile_id != profile_id || profile.content_version != version {
        return Err(unreadable());
    }
    let payload = public_profile(&profile);
    let digest = sha256_hex(payload.to_text().as_bytes());
    Ok(ProfileSharePreview { payload, digest })
}

fn public_profile(profile: &Profile) -> Value {
    let accepts = ACCEPTS
        .iter()
        .filter(|target| profile.accepts.iter().any(|entry| entry == **target))
        .map(|&target| Value::Text(target.to_owned()))
        .collect();
    let parameters = PUBLIC_PARAMETERS
        .into_iter()
        .filter_map(|name| {
            let spec = spec_of(name)?;
            let field = profile
                .parameters
                .iter()
                .find(|field| field.name == name && field.state == State::Known)?;
            let value = match (spec.kind, field.value.as_ref()?) {
                (Kind::Enum, ParamValue::Symbol(symbol)) => {
                    let token = spec.tokens.iter().find(|&&token| token == symbol)?;
                    Value::Text((*token).to_owned())
                }
                (Kind::Bool, ParamValue::Bool(value)) => Value::Bool(*value),
                _ => return None,
            };
            Some((name.to_owned(), value))
        })
        .collect();
    Value::Object(BTreeMap::from([
        (
            "format".to_owned(),
            Value::Text("public-factory-profile-1".to_owned()),
        ),
        ("accepts".to_owned(), Value::List(accepts)),
        ("parameters".to_owned(), Value::Object(parameters)),
    ]))
}
