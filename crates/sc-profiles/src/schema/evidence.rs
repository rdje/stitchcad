use super::{
    content_version, entry, id_is_good, version_pattern_is_good, ContentVersion, ParamValue,
    Parameter, Profile, Reader, Refusal, State,
};
use crate::registry::{spec_of, ACCEPTS};
use sc_store::{FilePath, Value};
use std::collections::BTreeMap;

mod ledger;

pub use ledger::{EvidenceBadge, EvidenceLedger, RevocationRecord, EVIDENCE_LEDGER_PATH};

/// One observation's verdict on its exact claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationResult {
    /// The observed artifacts satisfied the claim.
    Accepted,
    /// The observed artifacts failed the claim.
    Rejected,
    /// The procedure did not decide the claim.
    Inconclusive,
}

impl ObservationResult {
    fn read(value: &str) -> Option<Self> {
        match value {
            "accepted" => Some(Self::Accepted),
            "rejected" => Some(Self::Rejected),
            "inconclusive" => Some(Self::Inconclusive),
            _ => None,
        }
    }

    fn token(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Inconclusive => "inconclusive",
        }
    }
}

/// The exact Factory Profile field, receiver, settings and artifact bytes a procedure examined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimScope {
    profile_id: String,
    content_version: ContentVersion,
    parameter: String,
    value: ParamValue,
    vendor: String,
    product: String,
    version: String,
    target: String,
    import_settings: BTreeMap<String, Value>,
    artifact_hashes: BTreeMap<FilePath, String>,
    procedure: String,
}

impl ClaimScope {
    /// The profile's stable identifier.
    #[must_use]
    pub fn profile_id(&self) -> &str {
        &self.profile_id
    }

    /// The profile content version under which the claim was observed.
    #[must_use]
    pub const fn content_version(&self) -> ContentVersion {
        self.content_version
    }

    /// The registered parameter this observation concerns.
    #[must_use]
    pub fn parameter(&self) -> &str {
        &self.parameter
    }

    /// The exact observed value.
    #[must_use]
    pub const fn value(&self) -> &ParamValue {
        &self.value
    }

    /// Checks the receiver and artifact target against the profile's supported envelope.
    #[must_use]
    pub fn matches_receiver_and_target(&self, profile: &Profile) -> bool {
        self.vendor == profile.system.vendor
            && self.product == profile.system.product
            && profile.system.admits(&self.version)
            && profile.accepts.contains(&self.target)
    }

    fn matches_value(&self, parameter: &Parameter) -> bool {
        match parameter.state {
            State::Unknown => false,
            State::Choice | State::Preference => {
                parameter.value.as_ref() == Some(&self.value)
                    || parameter.domain.contains(&self.value)
                    || (parameter.domain.is_empty()
                        && matches!(
                            (&parameter.kind, &self.value),
                            (crate::Kind::Bool, ParamValue::Bool(_))
                        ))
            }
            State::Known | State::Assumed => parameter.value.as_ref() == Some(&self.value),
        }
    }

    fn matches_edition_field(&self, profile: &Profile, parameter: &Parameter) -> bool {
        self.profile_id == profile.profile_id
            && self.content_version <= profile.content_version
            && self.parameter == parameter.name
            && self.matches_receiver_and_target(profile)
    }

    fn matches_profile(&self, profile: &Profile, parameter: &Parameter) -> bool {
        self.matches_edition_field(profile, parameter) && self.matches_value(parameter)
    }

    fn entries(&self) -> BTreeMap<String, Value> {
        BTreeMap::from([
            entry(
                "claim",
                Value::Object(BTreeMap::from([
                    text_entry("profile_id", &self.profile_id),
                    text_entry("content_version", &self.content_version.to_string()),
                    text_entry("parameter", &self.parameter),
                    entry("value", self.value.to_value()),
                ])),
            ),
            entry(
                "system",
                Value::Object(BTreeMap::from([
                    text_entry("vendor", &self.vendor),
                    text_entry("product", &self.product),
                    text_entry("version", &self.version),
                ])),
            ),
            text_entry("target", &self.target),
            entry(
                "import_settings",
                Value::Object(self.import_settings.clone()),
            ),
            entry(
                "artifact_hashes",
                Value::Object(
                    self.artifact_hashes
                        .iter()
                        .map(|(path, digest)| text_entry(path.as_str(), digest))
                        .collect(),
                ),
            ),
            text_entry("procedure", &self.procedure),
        ])
    }
}

impl Profile {
    /// Reads a profile and checks each citation against the project's observation ledger.
    ///
    /// An older observation can remain cited when its field, value and receiver still apply.
    /// Its observed content version remains part of its badge scope.
    ///
    /// # Errors
    /// Refuses malformed profiles, missing observations and citations outside their exact claim.
    pub fn read_with_ledger(value: &Value, ledger: &EvidenceLedger) -> Result<Self, Vec<Refusal>> {
        let profile = Self::from_value(value)?;
        let mut refusals = Vec::new();
        for parameter in &profile.parameters {
            for (index, reference) in parameter.evidence.iter().enumerate() {
                let (code, message) = match ledger.observation(reference) {
                    Some(record) if record.scope().matches_profile(&profile, parameter) => continue,
                    Some(_) => (
                        "profile_evidence_scope",
                        "the observation does not match this field, value and receiver",
                    ),
                    None => (
                        "profile_evidence_dangling",
                        "no evidence observation matches this reference",
                    ),
                };
                refusals.push(Refusal {
                    code,
                    field: format!("parameters[{}].evidence[{index}]", parameter.name),
                    message: message.to_owned(),
                });
            }
        }
        if refusals.is_empty() {
            Ok(profile)
        } else {
            Err(refusals)
        }
    }
}

/// A durable observation about a single parameter claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRecord {
    id: String,
    scope: ClaimScope,
    observer: String,
    date: String,
    result: ObservationResult,
    supersedes: Option<String>,
}

impl EvidenceRecord {
    /// Reads an observation and validates every part of its scope.
    ///
    /// # Errors
    /// Returns field-linked refusals for malformed or unsupported evidence.
    pub fn read(value: &Value) -> Result<Self, Vec<Refusal>> {
        let mut reader = Reader {
            refusals: Vec::new(),
        };
        let record = read_record(&mut reader, value);
        if !reader.refusals.is_empty() {
            return Err(reader.refusals);
        }
        record.ok_or_else(|| {
            vec![Refusal {
                code: "evidence_incomplete",
                field: "evidence".to_owned(),
                message: "the observation is incomplete".to_owned(),
            }]
        })
    }

    /// The immutable identifier cited by a profile or later observation.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The exact scope of the observation.
    #[must_use]
    pub const fn scope(&self) -> &ClaimScope {
        &self.scope
    }

    /// The result recorded for this observation.
    #[must_use]
    pub const fn result(&self) -> ObservationResult {
        self.result
    }

    /// An earlier observation this one claims to supersede, if specified.
    #[must_use]
    pub fn supersedes(&self) -> Option<&str> {
        self.supersedes.as_deref()
    }

    /// The canonical representation of the observation.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut fields = self.scope.entries();
        fields.extend([
            entry("schema_version", Value::Int(1)),
            text_entry("id", &self.id),
            text_entry("observer", &self.observer),
            text_entry("date", &self.date),
            text_entry("result", self.result.token()),
        ]);
        if let Some(previous) = &self.supersedes {
            fields.insert("supersedes".to_owned(), Value::Text(previous.clone()));
        }
        Value::Object(fields)
    }
}

fn text_entry(name: &str, value: &str) -> (String, Value) {
    entry(name, Value::Text(value.to_owned()))
}

const EVIDENCE_FIELDS: [&str; 12] = [
    "schema_version",
    "id",
    "claim",
    "system",
    "target",
    "import_settings",
    "artifact_hashes",
    "procedure",
    "observer",
    "date",
    "result",
    "supersedes",
];

fn read_record(reader: &mut Reader, value: &Value) -> Option<EvidenceRecord> {
    let fields = reader.fields(value, "", &EVIDENCE_FIELDS)?;
    if let Some(version) = reader.required(fields, "schema_version", "schema_version") {
        if version.as_int() != Some(1) {
            reader.malformed("schema_version", "evidence schema version 1");
        }
    }
    let id = read_id(reader, fields, "id");
    let supersedes = fields
        .contains_key("supersedes")
        .then(|| read_id(reader, fields, "supersedes"))
        .flatten();
    let scope = read_scope(reader, fields);
    let observer = reader.text(fields, "observer", "observer");
    let date = reader.text(fields, "date", "date");
    if date.as_deref().is_some_and(|date| !date_is_valid(date)) {
        reader.malformed("date", "a calendar date of the form YYYY-MM-DD");
    }
    let result = reader.text(fields, "result", "result").and_then(|token| {
        let result = ObservationResult::read(&token);
        if result.is_none() {
            reader.malformed("result", "accepted, rejected or inconclusive");
        }
        result
    });
    Some(EvidenceRecord {
        id: id?,
        scope: scope?,
        observer: observer?,
        date: date?,
        result: result?,
        supersedes,
    })
}

fn read_id(reader: &mut Reader, fields: &BTreeMap<String, Value>, key: &str) -> Option<String> {
    let id = reader.text(fields, key, key)?;
    if !id.strip_prefix("ev:").is_some_and(|body| {
        !body.is_empty()
            && body
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:#".contains(&byte))
    }) {
        reader.malformed(key, "an evidence identifier beginning ev:");
    }
    Some(id)
}

fn read_scope(reader: &mut Reader, fields: &BTreeMap<String, Value>) -> Option<ClaimScope> {
    let claim = reader.required(fields, "claim", "claim").and_then(|claim| {
        reader.fields(
            claim,
            "claim",
            &["profile_id", "content_version", "parameter", "value"],
        )
    });
    let system = reader
        .required(fields, "system", "system")
        .and_then(|system| reader.fields(system, "system", &["vendor", "product", "version"]));
    let profile_id = claim.and_then(|claim| reader.text(claim, "profile_id", "claim.profile_id"));
    if profile_id.as_deref().is_some_and(|id| !id_is_good(id)) {
        reader.malformed("claim.profile_id", "lowercase letters, digits and dashes");
    }
    let content_version = claim.and_then(|claim| {
        let version = reader.text(claim, "content_version", "claim.content_version")?;
        let version = content_version(&version);
        if version.is_none() {
            reader.malformed("claim.content_version", "a profile version such as 1.3.0");
        }
        version
    });
    let parameter = claim.and_then(|claim| reader.text(claim, "parameter", "claim.parameter"));
    let value = claim.and_then(|claim| {
        let value = reader.required(claim, "value", "claim.value")?;
        let name = parameter.as_deref()?;
        let Some(spec) = spec_of(name) else {
            reader.malformed("claim.parameter", "a registered profile parameter");
            return None;
        };
        let value = reader.value_of(spec, value, "claim.value")?;
        if let ParamValue::Symbol(token) = &value {
            if !spec.tokens.contains(&token.as_str()) {
                reader.malformed(
                    "claim.value",
                    "a registered token for the claimed parameter",
                );
            }
        }
        Some(value)
    });
    let vendor = system.and_then(|system| reader.text(system, "vendor", "system.vendor"));
    let product = system.and_then(|system| reader.text(system, "product", "system.product"));
    let version = system.and_then(|system| reader.text(system, "version", "system.version"));
    if version
        .as_deref()
        .is_some_and(|version| !version_pattern_is_good(version) || version.ends_with(".x"))
    {
        reader.malformed("system.version", "an exact receiver version");
    }
    let target = reader.text(fields, "target", "target");
    if target
        .as_deref()
        .is_some_and(|target| !ACCEPTS.contains(&target))
    {
        reader.malformed("target", "a registered artifact target");
    }
    let import_settings = reader
        .required(fields, "import_settings", "import_settings")
        .and_then(|settings| {
            if let Some(settings) = settings.as_object() {
                Some(settings.clone())
            } else {
                reader.malformed("import_settings", "an object of explicit settings");
                None
            }
        });
    let hashes = reader
        .required(fields, "artifact_hashes", "artifact_hashes")
        .and_then(|hashes| read_hashes(reader, hashes));
    let procedure = reader.text(fields, "procedure", "procedure");
    Some(ClaimScope {
        profile_id: profile_id?,
        content_version: content_version?,
        parameter: parameter?,
        value: value?,
        vendor: vendor?,
        product: product?,
        version: version?,
        target: target?,
        import_settings: import_settings?,
        artifact_hashes: hashes?,
        procedure: procedure?,
    })
}

fn read_hashes(reader: &mut Reader, value: &Value) -> Option<BTreeMap<FilePath, String>> {
    let Some(fields) = value.as_object().filter(|fields| !fields.is_empty()) else {
        reader.malformed(
            "artifact_hashes",
            "an object with at least one artifact digest",
        );
        return None;
    };
    let mut hashes = BTreeMap::new();
    for (index, (path, value)) in fields.iter().enumerate() {
        let field = format!("artifact_hashes[{index}]");
        let Ok(path) = FilePath::new(path) else {
            reader.malformed(&field, "a repository-relative artifact path");
            continue;
        };
        let Some(digest) = value.as_text().filter(|text| {
            text.len() == 64
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        }) else {
            reader.malformed(&field, "a lowercase SHA-256 digest");
            continue;
        };
        hashes.insert(path, digest.to_owned());
    }
    Some(hashes)
}

/// Checks a Gregorian calendar date written as `YYYY-MM-DD`.
#[must_use]
pub fn date_is_valid(date: &str) -> bool {
    let mut parts = date.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return false;
    }
    if ![year, month, day]
        .iter()
        .all(|part| part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u16>(),
        month.parse::<u16>(),
        day.parse::<u16>(),
    ) else {
        return false;
    };
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        _ => return false,
    };
    year != 0 && (1..=last).contains(&day)
}
