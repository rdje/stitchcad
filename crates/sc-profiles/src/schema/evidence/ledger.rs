use super::{date_is_valid, read_id, text_entry, ClaimScope, EvidenceRecord, ObservationResult};
use crate::schema::{entry, Parameter, Profile, Reader, Refusal};
use sc_store::{parse, FilePath, Project, Value};
use std::collections::BTreeMap;

/// Project-relative location of the Factory Profile observation ledger.
pub const EVIDENCE_LEDGER_PATH: &str = "profiles/evidence.json";

/// The current view of observations for one exact claim scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceBadge {
    /// There is no observation for the queried scope.
    NoEvidence,
    /// Current observations support the claim.
    Accepted,
    /// Current observations reject the claim.
    Rejected,
    /// Current observations give both accepted and rejected results.
    Conflicting,
    /// Current observations could not decide the claim.
    Inconclusive,
    /// The scope has historical observations and all current evidence was withdrawn.
    Revoked,
}

impl EvidenceBadge {
    /// The badge's token in an evidence report.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::NoEvidence => "no_evidence",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Conflicting => "conflicting",
            Self::Inconclusive => "inconclusive",
            Self::Revoked => "revoked",
        }
    }
}

/// A withdrawal that keeps the original observation available for inspection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevocationRecord {
    id: String,
    revokes: String,
    observer: String,
    date: String,
    reason: String,
}

impl RevocationRecord {
    /// Reads the withdrawal's identifier, subject, observer, date and reason.
    ///
    /// # Errors
    /// Refuses a malformed field. The ledger checks whether the subject can be revoked.
    pub fn read(value: &Value) -> Result<Self, Vec<Refusal>> {
        let mut reader = Reader {
            refusals: Vec::new(),
        };
        let revocation = read_revocation(&mut reader, value);
        if !reader.refusals.is_empty() {
            return Err(reader.refusals);
        }
        revocation.ok_or_else(|| {
            vec![refusal(
                "evidence_revocation_malformed",
                "revocation",
                "the revocation is incomplete",
            )]
        })
    }

    /// The identifier assigned to this withdrawal.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The identifier of the observation that was withdrawn.
    #[must_use]
    pub fn revokes(&self) -> &str {
        &self.revokes
    }

    /// The canonical representation of the withdrawal.
    #[must_use]
    pub fn to_value(&self) -> Value {
        Value::Object(BTreeMap::from([
            text_entry("id", &self.id),
            text_entry("revokes", &self.revokes),
            text_entry("observer", &self.observer),
            text_entry("date", &self.date),
            text_entry("reason", &self.reason),
        ]))
    }
}

fn read_revocation(reader: &mut Reader, value: &Value) -> Option<RevocationRecord> {
    let fields = reader.fields(value, "", &["id", "revokes", "observer", "date", "reason"])?;
    let id = read_id(reader, fields, "id");
    let revokes = read_id(reader, fields, "revokes");
    let observer = reader.text(fields, "observer", "observer");
    let date = reader.text(fields, "date", "date");
    if date.as_deref().is_some_and(|date| !date_is_valid(date)) {
        reader.malformed("date", "a calendar date of the form YYYY-MM-DD");
    }
    let reason = reader.text(fields, "reason", "reason");
    Some(RevocationRecord {
        id: id?,
        revokes: revokes?,
        observer: observer?,
        date: date?,
        reason: reason?,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Observation(Box<EvidenceRecord>),
    Revocation(RevocationRecord),
}

impl Event {
    fn to_value(&self) -> Value {
        let field = match self {
            Self::Observation(record) => entry("observation", record.to_value()),
            Self::Revocation(record) => entry("revocation", record.to_value()),
        };
        Value::Object(BTreeMap::from([field]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ended {
    Superseded,
    Revoked,
}

fn observation_status(ended: Option<Ended>) -> &'static str {
    match ended {
        None => "active",
        Some(Ended::Superseded) => "superseded",
        Some(Ended::Revoked) => "revoked",
    }
}

#[derive(Default)]
struct BadgeEvidence {
    accepted: bool,
    rejected: bool,
    inconclusive: bool,
    revoked: bool,
}

impl BadgeEvidence {
    fn observe(&mut self, result: ObservationResult, ended: Option<Ended>) {
        match ended {
            Some(Ended::Revoked) => self.revoked = true,
            Some(Ended::Superseded) => {}
            None => match result {
                ObservationResult::Accepted => self.accepted = true,
                ObservationResult::Rejected => self.rejected = true,
                ObservationResult::Inconclusive => self.inconclusive = true,
            },
        }
    }

    fn badge(&self) -> EvidenceBadge {
        match (
            self.accepted,
            self.rejected,
            self.inconclusive,
            self.revoked,
        ) {
            (true, true, ..) => EvidenceBadge::Conflicting,
            (true, false, ..) => EvidenceBadge::Accepted,
            (false, true, ..) => EvidenceBadge::Rejected,
            (false, false, true, _) => EvidenceBadge::Inconclusive,
            (false, false, false, true) => EvidenceBadge::Revoked,
            (false, false, false, false) => EvidenceBadge::NoEvidence,
        }
    }
}

struct ScopeSummary {
    scope: Value,
    matches_value: bool,
    evidence: BadgeEvidence,
    observations: Vec<Value>,
}

impl ScopeSummary {
    fn into_value(self) -> Value {
        Value::Object(BTreeMap::from([
            entry("scope", self.scope),
            entry("matches_value", Value::Bool(self.matches_value)),
            text_entry("badge", self.evidence.badge().token()),
            entry("observations", Value::List(self.observations)),
        ]))
    }
}

/// An append-only collection of observations and withdrawals, keyed by their record IDs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EvidenceLedger {
    events: Vec<Event>,
    by_id: BTreeMap<String, usize>,
    ended: BTreeMap<String, Ended>,
}

impl EvidenceLedger {
    /// Reads the ledger in append order, validating each link against its predecessors.
    ///
    /// # Errors
    /// Refuses malformed events, repeated identifiers and invalid links. Error paths name the event.
    pub fn read(value: &Value) -> Result<Self, Vec<Refusal>> {
        let mut reader = Reader {
            refusals: Vec::new(),
        };
        let Some(fields) = reader.fields(value, "evidence_ledger", &["schema_version", "events"])
        else {
            return Err(reader.refusals);
        };
        let version = reader.required(fields, "schema_version", "schema_version");
        if version.is_some_and(|version| version.as_int() != Some(1)) {
            reader.malformed("schema_version", "evidence ledger schema version 1");
        }
        let events = reader.required(fields, "events", "events");
        if events.is_some_and(|events| events.as_list().is_none()) {
            reader.malformed("events", "an ordered list of observations and withdrawals");
        }
        if !reader.refusals.is_empty() {
            return Err(reader.refusals);
        }
        let mut ledger = Self::default();
        for (index, event) in events
            .and_then(Value::as_list)
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            ledger
                .read_event(event)
                .map_err(|refusals| within(refusals, &format!("events[{index}]")))?;
        }
        Ok(ledger)
    }

    fn read_event(&mut self, value: &Value) -> Result<(), Vec<Refusal>> {
        let Some(event) = value.as_object().filter(|fields| fields.len() == 1) else {
            return Err(vec![refusal(
                "evidence_event_malformed",
                "event",
                "an event must contain one observation or one revocation",
            )]);
        };
        if let Some(record) = event.get("observation") {
            let record =
                EvidenceRecord::read(record).map_err(|refusals| within(refusals, "observation"))?;
            return self
                .append(record)
                .map_err(|error| within(vec![error], "observation"));
        }
        if let Some(record) = event.get("revocation") {
            let record = RevocationRecord::read(record)
                .map_err(|refusals| within(refusals, "revocation"))?;
            return self
                .revoke(record)
                .map_err(|error| within(vec![error], "revocation"));
        }
        Err(vec![refusal(
            "evidence_event_malformed",
            "event",
            "an event must contain one observation or one revocation",
        )])
    }

    /// Appends an observation. A replacement must name an active observation of the same scope.
    ///
    /// # Errors
    /// Refuses a reused ID, a missing or inactive predecessor, or any change to the claim scope.
    pub fn append(&mut self, record: EvidenceRecord) -> Result<(), Refusal> {
        self.require_unused(record.id())?;
        if let Some(id) = record.supersedes() {
            let old = self.active_observation(id, "supersedes")?;
            if old.scope() != record.scope() {
                return Err(refusal(
                    "evidence_scope_mismatch",
                    "supersedes",
                    "a replacement must keep the original claim scope",
                ));
            }
            self.ended.insert(id.to_owned(), Ended::Superseded);
        }
        self.by_id.insert(record.id().to_owned(), self.events.len());
        self.events.push(Event::Observation(Box::new(record)));
        Ok(())
    }

    /// Appends a withdrawal of the named active observation.
    ///
    /// # Errors
    /// Refuses a reused ID or an absent or inactive observation.
    pub fn revoke(&mut self, record: RevocationRecord) -> Result<(), Refusal> {
        self.require_unused(record.id())?;
        self.active_observation(record.revokes(), "revokes")?;
        self.ended
            .insert(record.revokes().to_owned(), Ended::Revoked);
        self.by_id.insert(record.id().to_owned(), self.events.len());
        self.events.push(Event::Revocation(record));
        Ok(())
    }

    fn require_unused(&self, id: &str) -> Result<(), Refusal> {
        if self.by_id.contains_key(id) {
            return Err(refusal(
                "evidence_id_used",
                "id",
                "the ledger already holds this id",
            ));
        }
        Ok(())
    }

    fn active_observation(&self, id: &str, field: &str) -> Result<&EvidenceRecord, Refusal> {
        let record = self.observation(id).ok_or_else(|| {
            refusal(
                "evidence_link_missing",
                field,
                "no earlier observation matches this reference",
            )
        })?;
        if self.ended.contains_key(id) {
            return Err(refusal(
                "evidence_link_inactive",
                field,
                "this observation has already been superseded or revoked",
            ));
        }
        Ok(record)
    }

    /// An observation by its ID, including any historical observation.
    #[must_use]
    pub fn observation(&self, id: &str) -> Option<&EvidenceRecord> {
        match self.events.get(*self.by_id.get(id)?)? {
            Event::Observation(record) => Some(record),
            Event::Revocation(_) => None,
        }
    }

    /// A withdrawal by its ID.
    #[must_use]
    pub fn revocation(&self, id: &str) -> Option<&RevocationRecord> {
        match self.events.get(*self.by_id.get(id)?)? {
            Event::Observation(_) => None,
            Event::Revocation(record) => Some(record),
        }
    }

    /// Observations that can be cited for a field in a checked edition, in ledger order.
    /// Historical observations retain their current superseded or revoked status.
    #[must_use]
    pub fn observations_for(&self, profile: &Profile, parameter: &Parameter) -> Vec<Value> {
        self.events
            .iter()
            .filter_map(|event| {
                let Event::Observation(record) = event else {
                    return None;
                };
                if !record.scope().matches_profile(profile, parameter) {
                    return None;
                }
                let status = observation_status(self.ended.get(record.id()).copied());
                Some(Value::Object(BTreeMap::from([
                    entry("observation", record.to_value()),
                    text_entry("status", status),
                ])))
            })
            .collect()
    }

    /// Groups observations by exact claim for a field in the checked receiver and artifact envelope.
    /// Reports observed values for open fields and says which values match the saved field.
    #[must_use]
    pub fn scopes_for(&self, profile: &Profile, parameter: &Parameter) -> Vec<Value> {
        let mut scopes = BTreeMap::new();
        for event in &self.events {
            let Event::Observation(record) = event else {
                continue;
            };
            let scope = record.scope();
            if !scope.matches_edition_field(profile, parameter) {
                continue;
            }
            let scope_value = Value::Object(scope.entries());
            let report = scopes
                .entry(scope_value.to_text())
                .or_insert_with(|| ScopeSummary {
                    scope: scope_value,
                    matches_value: scope.matches_value(parameter),
                    evidence: BadgeEvidence::default(),
                    observations: Vec::new(),
                });
            let ended = self.ended.get(record.id()).copied();
            let result = record.result();
            report.evidence.observe(result, ended);
            report.observations.push(Value::Object(BTreeMap::from([
                text_entry("id", record.id()),
                text_entry("result", result.token()),
                text_entry("status", observation_status(ended)),
                text_entry("observer", &record.observer),
                text_entry("date", &record.date),
            ])));
        }
        scopes.into_values().map(ScopeSummary::into_value).collect()
    }

    /// Derives the current badge for the exact observed field, settings and bytes.
    #[must_use]
    pub fn badge(&self, scope: &ClaimScope) -> EvidenceBadge {
        let mut evidence = BadgeEvidence::default();
        for event in &self.events {
            let Event::Observation(record) = event else {
                continue;
            };
            if record.scope() != scope {
                continue;
            }
            evidence.observe(record.result(), self.ended.get(record.id()).copied());
        }
        evidence.badge()
    }

    /// The canonical ledger with all original events in their append order.
    #[must_use]
    pub fn to_value(&self) -> Value {
        Value::Object(BTreeMap::from([
            entry("schema_version", Value::Int(1)),
            entry(
                "events",
                Value::List(self.events.iter().map(Event::to_value).collect()),
            ),
        ]))
    }

    /// Loads the ledger from a project. A project with no ledger starts empty.
    ///
    /// # Errors
    /// Refuses an unreadable or invalid ledger.
    pub fn load(project: &Project) -> Result<Self, Vec<Refusal>> {
        let path = ledger_path()?;
        let Some(bytes) = project.file(&path) else {
            return Ok(Self::default());
        };
        let text = std::str::from_utf8(bytes).map_err(|error| {
            vec![refusal(
                "evidence_ledger_text",
                EVIDENCE_LEDGER_PATH,
                error.to_string(),
            )]
        })?;
        let value = parse(text).map_err(|error| {
            vec![refusal(
                "evidence_ledger_text",
                EVIDENCE_LEDGER_PATH,
                error.to_string(),
            )]
        })?;
        Self::read(&value)
    }

    /// Stages an append-only ledger for the project's next atomic save.
    ///
    /// # Errors
    /// Refuses a change or removal of any previously staged observation or withdrawal.
    pub fn stage(&self, project: &mut Project) -> Result<(), Vec<Refusal>> {
        let previous = Self::load(project)?;
        if !self.events.starts_with(&previous.events) {
            return Err(vec![refusal(
                "evidence_history_changed",
                EVIDENCE_LEDGER_PATH,
                "the previous observations and withdrawals must remain the same",
            )]);
        }
        project
            .set_file(ledger_path()?, self.to_value().to_text())
            .map_err(|error| {
                vec![refusal(
                    "evidence_ledger_write",
                    EVIDENCE_LEDGER_PATH,
                    error.to_string(),
                )]
            })
    }
}

fn ledger_path() -> Result<FilePath, Vec<Refusal>> {
    FilePath::new(EVIDENCE_LEDGER_PATH).map_err(|error| {
        vec![refusal(
            "evidence_ledger_path",
            EVIDENCE_LEDGER_PATH,
            error.to_string(),
        )]
    })
}

fn refusal(code: &'static str, field: &str, message: impl Into<String>) -> Refusal {
    Refusal {
        code,
        field: field.to_owned(),
        message: message.into(),
    }
}

fn within(mut refusals: Vec<Refusal>, parent: &str) -> Vec<Refusal> {
    for refusal in &mut refusals {
        refusal.field = format!("{parent}.{}", refusal.field);
    }
    refusals
}
