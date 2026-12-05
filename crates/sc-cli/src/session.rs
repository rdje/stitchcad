//! Replays a session: every change goes through the command bus, with revision checks and undo.
use crate::artifact_profile::{
    compose_named_fields, production_policy_fields, require_release_references, write_profile_hpgl,
    write_profile_pdf, DraftComposition, DraftShrinkage, DxfProfileInputs, ProfilePlotPolicy,
};
use crate::design::{build, declaration, Identities, Input, DYNAMIC_ID_BASE};
use crate::draft::{DraftBindingError, DraftModel, Drawing};
use crate::outline::svg;
use crate::release_manifest::{
    artifact_requests, candidate_path, check_attachments, check_candidate, declared_cut_scope,
    declared_ease_scope, declared_material_scope, declared_size_scope, manifest_preview,
    notion_scope, quote_inventory, quote_issue, quote_order_quantities, quote_pom_chart,
    quote_stitch_scope, read_candidate_files, render_quote_document, retain_verified_members,
    sewing_scope, stage_candidate, ManifestScope, ProductionCheck, QuoteScope,
};
use core::cell::{OnceCell, RefCell};
use core::fmt;
use sc_constraints::{
    Binding, Catalog, Domain, Expr, Limits, Outcome, Problem, Rule, TemplatePart, Value as Fact,
    Variable, AST_VERSION,
};
use sc_core::{
    command::{
        ArtifactStage, ChangeDrafting, ChangeMeasurement, CommandActorClaim, CommandAuditSequence,
        CommandAuthority, CommandAuthoritySnapshot, CommandAuthoritySource, CommandBus,
        CommandGrant, CommandGrantStatus, CommandGroupCommitError, CommandGroupId,
        CommandGroupPreviewError, CommandHistoryChange, CommandHistoryDirection,
        CommandHistoryRequest, CommandId, CommandIdempotencyKey, CommandMutation,
        CommandMutationContext, CommandMutationGroup, CommandOperationLimits, CommandQuery,
        CommandRequest, CommandResult, CommandRevisionChange, CommandScope, CommandSnapshotContext,
        DesignRevision, MutationPayload, QueryPayload,
    },
    design::{DesignGarment, DesignInputs, DesignResourceLimits, DesignSewing},
    ontology::{
        AuthoredDraftPiece, EntityId, IdError, SelectedProfilePin, SelectedProfilePinDefinition,
    },
    recipe::{
        FormulaCheckedStatementKind, FormulaRecipeExecutionLimits, FormulaScalarExecutionContext,
        FormulaSizeContext, FormulaToleranceContext,
    },
    value::LengthDeclaration,
};
use sc_measure::DesignSources;
use sc_profiles::{
    check_cutting_width, check_offset_knife_radius, check_succession, preview_profile_share,
    CandidateOutcome, ContentVersion, EvidenceLedger, EvidenceRecord, GeometryRejection, Parameter,
    Profile, ProfileSharePreview, Refusal, RevocationRecord, EVIDENCE_LEDGER_PATH, SCHEMA_VERSION,
};
use sc_store::{FilePath, Project, ProjectError, ProjectStore, Repository, Value};
use sc_units::Length;
use std::collections::{BTreeMap, VecDeque};
use std::num::{NonZeroU64, NonZeroUsize};
use std::time::{Duration, SystemTime};

const FORMAT: i64 = 1;
const UNDO_DEPTH: usize = 256;
const MAX_ACTIONS: usize = 4096;

/// Why a session stopped. It prints as canonical text, and the program exits nonzero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    step: Option<usize>,
    code: &'static str,
    message: String,
    field: Option<String>,
    details: Option<Box<Value>>,
}

impl Failure {
    /// The command line itself was wrong.
    #[must_use]
    pub fn usage(message: &str) -> Self {
        Self::inspection("usage", message)
    }

    /// The stable diagnostic token used by front ends.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    fn session(message: impl Into<String>) -> Self {
        Self::inspection("session", message)
    }

    fn at(step: usize, code: &'static str, message: impl Into<String>) -> Self {
        let mut failure = Self::inspection(code, message);
        failure.step = Some(step);
        failure
    }

    fn inspection(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            step: None,
            code,
            message: message.into(),
            field: None,
            details: None,
        }
    }

    fn with_field(mut self, field: &str) -> Self {
        self.field = (!field.is_empty()).then(|| field.to_owned());
        self
    }

    fn profile(step: usize, refusal: &Refusal) -> Self {
        let mut failure = Self::from(refusal);
        failure.step = Some(step);
        failure
    }

    fn command_commit<E: fmt::Debug>(step: usize, error: CommandGroupCommitError<E>) -> Self {
        let refused = || Self::at(step, "refused", error.to_string());
        let CommandGroupCommitError::Precondition {
            issue,
            history_from,
            changes,
        } = &error
        else {
            return refused();
        };
        let CommandGroupPreviewError::RevisionMismatch {
            requested, current, ..
        } = issue.as_ref()
        else {
            return refused();
        };
        let mut failure = Self::at(
            step,
            "command_revision_stale",
            format!(
                "The edit expected revision {requested}, but the current revision is {current}."
            ),
        )
        .with_field("expect_revision");
        failure.details = Some(Box::new(Value::Object(BTreeMap::from([
            (
                "requested_revision".to_owned(),
                Value::Text(requested.to_string()),
            ),
            (
                "current_revision".to_owned(),
                Value::Text(current.to_string()),
            ),
            (
                "history_from".to_owned(),
                Value::Text(history_from.to_string()),
            ),
            (
                "changes".to_owned(),
                Value::List(changes.iter().map(revision_change_record).collect()),
            ),
        ]))));
        failure
    }

    /// The structured diagnostic.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut fields = BTreeMap::new();
        fields.insert("failed".to_owned(), Value::Text(self.code.to_owned()));
        fields.insert("message".to_owned(), Value::Text(self.message.clone()));
        if let Some(field) = &self.field {
            fields.insert("field".to_owned(), Value::Text(field.clone()));
        }
        if let Some(details) = &self.details {
            fields.insert("details".to_owned(), details.as_ref().clone());
        }
        if let Some(step) = self.step {
            fields.insert(
                "step".to_owned(),
                Value::Int(i64::try_from(step).unwrap_or(i64::MAX)),
            );
        }
        Value::Object(fields)
    }
}

impl From<&Refusal> for Failure {
    fn from(refusal: &Refusal) -> Self {
        Self::inspection(
            refusal.code,
            format!("{}: {}", refusal.field, refusal.message),
        )
        .with_field(&refusal.field)
    }
}

// The session's single local operator, holding inspect and commit over this design. The time is fixed: nothing
// about a replay depends on when it runs.
struct LocalOperator {
    actor: CommandActorClaim,
    grants: Vec<CommandGrant>,
}

impl CommandAuthoritySource for LocalOperator {
    fn snapshot(&self) -> CommandAuthoritySnapshot<'_> {
        CommandAuthoritySnapshot {
            authenticated_actor: Some(self.actor),
            observed_at: SystemTime::UNIX_EPOCH + Duration::from_secs(1),
            grants: &self.grants,
        }
    }
}

fn field<'a>(fields: &'a BTreeMap<String, Value>, name: &str) -> Result<&'a Value, Failure> {
    fields
        .get(name)
        .ok_or_else(|| Failure::session(format!("the session has no {name} field")))
}

fn read_inputs(fields: &BTreeMap<String, Value>) -> Result<Vec<Input>, Failure> {
    let list = field(fields, "inputs")?
        .as_list()
        .ok_or_else(|| Failure::session("inputs must be a list"))?;
    let mut inputs = Vec::new();
    for item in list {
        let item = item
            .as_object()
            .ok_or_else(|| Failure::session("an input must be an object"))?;
        let token = field(item, "token")?
            .as_text()
            .ok_or_else(|| Failure::session("an input's token must be text"))?;
        let value = field(item, "um")?.as_int().ok_or_else(|| {
            Failure::session(format!(
                "{token}'s um must be a whole number of micrometres"
            ))
        })?;
        let value = Length::from_micrometres(value)
            .map_err(|error| Failure::session(format!("{token}: {error}")))?;
        inputs.push(Input {
            token: token.to_owned(),
            value,
        });
    }
    Ok(inputs)
}

struct Session<R: Repository> {
    identities: Identities,
    design: EntityId,
    actor: CommandActorClaim,
    bus: CommandBus<DesignSources, LocalOperator>,
    inputs: Vec<Input>,
    undo: VecDeque<CommandMutationGroup>,
    redo: Vec<CommandMutationGroup>,
    history_change: Option<CommandHistoryChange>,
    next_id: u128,
    store: ProjectStore<R>,
    // What the project holds beyond what this session authors, so a save keeps unknown fields and files.
    base: Project,
    saved_digest: Option<String>,
    design_text: String,
    recipe: String,
    // What fits came to, by exactly what they depend on, so that it is invisible except in how long it takes.
    fits_solved: RefCell<BTreeMap<String, Vec<Input>>>,
    drawing: Option<String>,
    pattern: Option<sc_artifacts::Pattern>,
    authorities: Vec<CommandAuthority>,
    // Every step that changed anything, and who took it.
    trace: Vec<Value>,
}

struct FactoryDraftRequest<'a> {
    fields: &'a BTreeMap<String, Value>,
    pin: SelectedProfilePin,
    profile: Profile,
    cut_labels: Option<&'a BTreeMap<String, String>>,
}

struct SavedDraft {
    text: String,
    document: BTreeMap<String, Value>,
}

struct PreparedDraft {
    document: BTreeMap<String, Value>,
    next_id: u128,
    changed: bool,
}

struct FactoryProfileSelection<'a> {
    fields: &'a BTreeMap<String, Value>,
    pin: SelectedProfilePin,
    path: FilePath,
}

impl<R: Repository> Session<R> {
    fn revision(&self) -> DesignRevision {
        self.bus.state().inputs().revision().clone()
    }

    fn change(
        &mut self,
        step: usize,
        token: &str,
        value: Length,
        expected: Option<DesignRevision>,
    ) -> Result<Value, Failure> {
        let at = self
            .inputs
            .iter()
            .position(|input| input.token == token)
            .ok_or_else(|| {
                Failure::at(step, "unknown_input", format!("no input is named {token}"))
            })?;
        let ordinal = u128::try_from(at).unwrap_or(0);
        let replacement = declaration(self.identities, ordinal, value)
            .map_err(|message| Failure::at(step, "invalid_value", message))?;
        let revision = expected.unwrap_or_else(|| self.revision());
        let mut inputs = self.inputs.clone();
        if let Some(input) = inputs.get_mut(at) {
            input.value = value;
        }
        let draft = if revision == self.revision() {
            self.reflow_draft(step, &inputs, &replacement)?
        } else {
            None
        };
        let mut next_id = self.next_id;
        let refused = |message| Failure::at(step, "refused", message);
        let mut issue = || {
            self.identities
                .issue(&mut next_id)
                .map_err(|error| refused(error.to_string()))
        };
        let group_id = CommandGroupId::from_entity_id(issue()?);
        let mut context = || -> Result<_, Failure> {
            let key = CommandIdempotencyKey::from_entity_id(issue()?);
            Ok(CommandMutationContext::new(
                self.design,
                self.actor,
                revision.clone(),
                key,
                Some(group_id),
            ))
        };
        let payload = MutationPayload::ChangeMeasurement(ChangeMeasurement::new(
            self.identities.measurement(ordinal),
            replacement,
        ));
        let mut mutations = vec![CommandMutation::new(context()?, payload)];
        if let Some(draft) = draft {
            mutations.push(CommandMutation::new(
                context()?,
                MutationPayload::ChangeDrafting(draft),
            ));
        }
        let group = CommandMutationGroup::new(group_id, mutations)
            .map_err(|error| refused(error.to_string()))?;
        let accepted = self
            .bus
            .commit_group(&group)
            .map_err(|error| Failure::command_commit(step, error))?;
        self.inputs = inputs;
        self.next_id = next_id;
        self.record_edit(group, accepted.entry().commit().history());
        self.pattern = None;
        Ok(Value::Text(self.revision_text()))
    }

    fn record_edit(&mut self, group: CommandMutationGroup, history: &CommandHistoryChange) {
        if history.dropped_undo().is_some() {
            self.undo.pop_front();
        }
        if history.dropped_undo().is_some() || !history.discarded_redo().is_empty() {
            self.history_change = Some(history.clone());
        }
        self.undo.push_back(group);
        self.redo.clear();
    }

    fn reflow_draft(
        &self,
        step: usize,
        inputs: &[Input],
        replacement: &LengthDeclaration,
    ) -> Result<Option<ChangeDrafting>, Failure> {
        let base = self.bus.state();
        let (Some((document, updated)), Some(rows)) =
            (self.current_draft(), base.authored_draft_pieces())
        else {
            return Ok(None);
        };
        let fail = |message| Failure::at(step, "draft", message);
        let canonical = base
            .inputs()
            .inputs()
            .with_length_declaration(replacement.clone())
            .map_err(|error| fail(error.to_string()))?;
        let model = self
            .solved(step, inputs, Some(&document))
            .and_then(|solved| {
                self.evaluated(step, &solved)
                    .map(|result| known_lengths(&solved, &result))
            })
            .ok()
            .and_then(|known| {
                crate::draft::drawing(
                    &known,
                    &document,
                    &self.design_text,
                    &self.revision_text(),
                    None,
                )
                .ok()
            })
            .and_then(|drawing| drawing.model(&document, base, &canonical).ok());
        let model = match model {
            Some(model) => model,
            None if has_draft_model(base) => {
                crate::draft::clear_draft_model(base, &canonical).map_err(fail)?
            }
            None => return Ok(None),
        };
        let (text, rows) = if updated {
            let rows = crate::draft::authored_draft_pieces(&document).map_err(fail)?;
            (Value::Object(document).to_text(), rows)
        } else {
            (base.definition().drafting.clone(), rows.to_vec())
        };
        Ok(Some(draft_model_change(text, rows, model)))
    }

    fn history(
        &mut self,
        step: usize,
        direction: CommandHistoryDirection,
    ) -> Result<Value, Failure> {
        let (name, source) = match direction {
            CommandHistoryDirection::Undo => ("undo", self.undo.back()),
            CommandHistoryDirection::Redo => ("redo", self.redo.last()),
        };
        let original = source.ok_or_else(|| {
            Failure::at(
                step,
                "nothing_to_change",
                format!("there is nothing to {name}"),
            )
        })?;
        let mut next_id = self.next_id;
        let key = CommandIdempotencyKey::from_entity_id(
            self.identities
                .issue(&mut next_id)
                .map_err(|error| Failure::at(step, "refused", error.to_string()))?,
        );
        let context = CommandMutationContext::new(
            self.design,
            self.actor,
            self.revision(),
            key,
            Some(original.id()),
        );
        let request = CommandHistoryRequest::new(context, original.clone(), direction)
            .map_err(|error| Failure::at(step, "refused", error.to_string()))?;
        self.bus
            .apply_history(&request)
            .map_err(|error| Failure::at(step, "refused", error.to_string()))?;
        self.next_id = next_id;
        match direction {
            CommandHistoryDirection::Undo => self.redo.extend(self.undo.pop_back()),
            CommandHistoryDirection::Redo => self.undo.extend(self.redo.pop()),
        }
        self.sync_inputs();
        self.pattern = None;
        Ok(Value::Text(self.revision_text()))
    }

    // After history moves, the Design is the authority on each value.
    fn sync_inputs(&mut self) {
        let lengths = self.bus.state().inputs().inputs().lengths().to_vec();
        for (input, length) in self.inputs.iter_mut().zip(lengths) {
            if let sc_core::value::LengthState::Known { value, .. } = length.definition().state {
                input.value = value;
            }
        }
    }

    fn revision_text(&self) -> String {
        self.revision().to_string()
    }

    fn record_trace(&mut self, what: &str, step: usize, history: Option<Value>) {
        let mut record = BTreeMap::new();
        record.insert("do".to_owned(), Value::Text(what.to_owned()));
        record.insert(
            "step".to_owned(),
            Value::Int(i64::try_from(step).unwrap_or(i64::MAX)),
        );
        record.insert("revision".to_owned(), Value::Text(self.revision_text()));
        record.insert(
            "initiator".to_owned(),
            Value::Text(self.actor.initiator().to_string()),
        );
        record.insert(
            "principal".to_owned(),
            Value::Text(self.actor.principal().to_string()),
        );
        let kind = match self.actor {
            CommandActorClaim::Human(_) => "human",
            CommandActorClaim::Agent { .. } => "agent",
        };
        record.insert("actor".to_owned(), Value::Text(kind.to_owned()));
        if let Some(history) = history {
            record.insert("history".to_owned(), history);
        }
        self.trace.push(Value::Object(record));
    }

    // What closing each closure of the drawing does, from the drawing itself.
    fn closures(&self, step: usize) -> Result<Value, Failure> {
        let pattern = self.pattern.as_ref().ok_or_else(|| {
            Failure::at(step, "closures", "closures needs a draft first".to_owned())
        })?;
        Ok(Value::List(
            sc_artifacts::closure_reports(pattern)
                .iter()
                .map(sc_artifacts::ClosureReport::to_value)
                .collect(),
        ))
    }

    fn walk(&self, step: usize) -> Result<Value, Failure> {
        let pattern = self
            .pattern
            .as_ref()
            .ok_or_else(|| Failure::at(step, "walk", "a walk needs a draft first".to_owned()))?;
        let reports = sc_artifacts::walk(pattern).map_err(|error| {
            Failure::at(
                step,
                "walk",
                format!("the seam {}: {}", error.seam, error.message),
            )
        })?;
        Ok(Value::List(
            reports
                .iter()
                .map(sc_artifacts::WalkReport::to_value)
                .collect(),
        ))
    }

    // Adds an entry to one of the document's lists, as one edit.
    fn document_with(
        &self,
        step: usize,
        list: &str,
        entry: Value,
    ) -> Result<BTreeMap<String, Value>, Failure> {
        let mut document = self.document().ok_or_else(|| {
            Failure::at(
                step,
                "draft",
                "there is nothing drafted to edit yet".to_owned(),
            )
        })?;
        let mut items = document
            .get(list)
            .and_then(Value::as_list)
            .map(<[Value]>::to_vec)
            .unwrap_or_default();
        items.push(entry);
        document.insert(list.to_owned(), Value::List(items));
        Ok(document)
    }

    fn plant_balance_notch(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "plant_balance_notch", message);
        let mut entry = fields.clone();
        entry.remove("do");
        let document = self.document_with(step, "balance_notches", Value::Object(entry))?;
        let candidate = self.prepare_document(step, document)?;
        let known = self.lengths_for(step, Some(&candidate.document))?;
        let drawing = crate::draft::drawing(
            &known,
            &candidate.document,
            &self.design_text,
            &self.revision_text(),
            None,
        )
        .map_err(fail)?;
        self.commit_document(step, &candidate, &drawing)?;
        Ok(Value::Text(self.revision_text()))
    }

    // Truing never moves a thing it was not asked to. The caller says which side and how far it will accept, the differential before and after are reported, and anything left is
    // what the seam declares as ease.
    fn true_seam(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "true_seam", message);
        let name = fields
            .get("seam")
            .and_then(Value::as_text)
            .ok_or_else(|| fail("a true names its seam".to_owned()))?
            .to_owned();
        let limit = fields
            .get("limit_um")
            .and_then(Value::as_int)
            .ok_or_else(|| fail("a true says how far it may move, as limit_um".to_owned()))?;
        let known = self.lengths(step)?;
        let before_document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to true yet".to_owned()))?;
        let before = crate::draft::draft(
            &known,
            &before_document,
            &self.design_text,
            &self.revision_text(),
        )
        .map_err(fail)?;
        let mut entry = fields.clone();
        entry.remove("do");
        entry.remove("limit_um");
        let document = self.document_with(step, "trues", Value::Object(entry))?;
        let candidate = self.prepare_document(step, document)?;
        let after = crate::draft::drawing(
            &known,
            &candidate.document,
            &self.design_text,
            &self.revision_text(),
            None,
        )
        .map_err(fail)?;
        let report =
            |pattern: &sc_artifacts::Pattern| -> Result<sc_artifacts::WalkReport, Failure> {
                sc_artifacts::walk(pattern)
                    .map_err(|error| fail(format!("the seam {}: {}", error.seam, error.message)))?
                    .into_iter()
                    .find(|item| item.seam == name)
                    .ok_or_else(|| fail(format!("no seam is named {name}")))
            };
        let (was, now) = (report(&before)?, report(&after.pattern)?);
        let moved = was.unexplained.abs();
        if moved > limit {
            return Err(fail(format!(
                "truing {name} would move an end by {moved}, past the limit of {limit}"
            )));
        }
        // An end in the middle of an edge, or on a mirror, is not a corner this piece can move, and a true that changed nothing is not a true.
        if now.finding == "defect" {
            return Err(fail(format!(
                "truing {name} leaves it out by {}, because the end of that side is not a corner of a piece that can move",
                now.unexplained
            )));
        }
        self.commit_document(step, &candidate, &after)?;
        let mut result = BTreeMap::new();
        result.insert("moved_um".to_owned(), Value::Int(moved));
        result.insert("before".to_owned(), was.to_value());
        result.insert("after".to_owned(), now.to_value());
        Ok(Value::Object(result))
    }

    // A changed document, drawn first so that what cannot be drawn changes nothing, then committed as one edit.
    fn commit_edited(
        &mut self,
        step: usize,
        word: &'static str,
        document: BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let candidate = self.prepare_document(step, document)?;
        let known = self.lengths_for(step, Some(&candidate.document))?;
        let drawing = crate::draft::drawing(
            &known,
            &candidate.document,
            &self.design_text,
            &self.revision_text(),
            None,
        )
        .map_err(|message| Failure::at(step, word, message))?;
        self.commit_document(step, &candidate, &drawing)?;
        let mut result = BTreeMap::new();
        result.insert("revision".to_owned(), Value::Text(self.revision_text()));
        result.insert(
            "repairs".to_owned(),
            Value::List(
                drawing
                    .pattern
                    .repairs
                    .iter()
                    .map(sc_artifacts::Repair::to_value)
                    .collect(),
            ),
        );
        Ok(Value::Object(result))
    }

    // An edit to an edge is an entry in its piece's description, done again at every draft, so it follows a changed measurement. What it orphans is reported, and it changes nothing else.
    fn edit_edge(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "edit_edge", message);
        let mut entry = fields.clone();
        entry.remove("do");
        let name = entry
            .remove("piece")
            .and_then(|value| value.as_text().map(str::to_owned))
            .ok_or_else(|| fail("an edit names its piece".to_owned()))?;
        let mut document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to edit yet".to_owned()))?;
        let piece = piece_in(&mut document, &name)
            .ok_or_else(|| fail(format!("no piece is named {name}")))?;
        if piece.contains_key("mirror_of") {
            return Err(fail(format!(
                "{name} is a mirror, so an edit to it is made on the piece it mirrors"
            )));
        }
        let mut edits = piece
            .get("edits")
            .and_then(Value::as_list)
            .map(<[Value]>::to_vec)
            .unwrap_or_default();
        edits.push(Value::Object(entry));
        piece.insert("edits".to_owned(), Value::List(edits));
        self.commit_edited(step, "edit_edge", document)
    }

    fn references(&self, step: usize) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "references", message);
        let known = self.lengths(step)?;
        let document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to look at yet".to_owned()))?;
        crate::draft::references(
            &known,
            &document,
            &self.design_text,
            &self.revision_text(),
            self.bus.state(),
        )
        .map_err(fail)
    }

    fn inspect_draft_pieces(
        &self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        if fields.keys().any(|key| key != "do") {
            return Err(Failure::at(
                step,
                "invalid_input",
                "inspect_draft_pieces takes no arguments",
            ));
        }
        let query = CommandRequest::Query(CommandQuery::new(
            CommandSnapshotContext::new(self.design, self.actor, self.revision()),
            QueryPayload::GetPieceList,
        ));
        let CommandResult::PieceList(pieces) = self
            .bus
            .execute(&query)
            .map_err(|error| Failure::at(step, "refused", error.to_string()))?;
        let Some((document, _)) = pieces.draft_source().and_then(|source| {
            crate::draft::current_document(source, pieces.authored_draft_pieces(), pieces.pieces())
        }) else {
            return Err(Failure::at(
                step,
                "no_draft",
                "the design has no authored draft",
            ));
        };
        crate::draft::inspect_draft_pieces(&document, pieces)
            .map_err(|error| Failure::at(step, "draft", error))
    }

    // Every size of the set, each a fresh evaluation of the recipe with nothing inherited from another. It changes nothing in the Design.
    fn regenerate(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "regenerate", message);
        let document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to size yet".to_owned()))?;
        let sizes = crate::family::sizes_of(&document).map_err(fail)?;
        let mut reports = Vec::with_capacity(sizes.list.len());
        let mut family = Vec::with_capacity(sizes.list.len());
        for size in &sizes.list {
            let at_size = |message: String| fail(format!("size {}: {message}", size.name));
            let inputs = crate::family::inputs_at(&self.inputs, size).map_err(fail)?;
            let mut described = document.clone();
            described.insert("size".to_owned(), Value::Text(size.name.clone()));
            let solved = self
                .solved(step, &inputs, Some(&described))
                .map_err(|failure| at_size(failure.message))?;
            let evaluated = self
                .evaluated(step, &solved)
                .map_err(|failure| at_size(failure.message))?;
            let known = known_lengths(&solved, &evaluated);
            let pattern =
                crate::draft::draft(&known, &described, &self.design_text, &self.revision_text())
                    .map_err(at_size)?;
            let walked = sc_artifacts::walk(&pattern)
                .map_err(|error| at_size(format!("the seam {}: {}", error.seam, error.message)))?;
            let closures = sc_artifacts::closure_reports(&pattern);
            let text = sc_artifacts::to_canonical_text(&pattern);
            let mut report = BTreeMap::new();
            report.insert("size".to_owned(), Value::Text(size.name.clone()));
            report.insert(
                "canonical_sha256".to_owned(),
                Value::Text(sc_store::sha256_hex(text.as_bytes())),
            );
            report.insert(
                "walk".to_owned(),
                Value::List(
                    walked
                        .iter()
                        .map(sc_artifacts::WalkReport::to_value)
                        .collect(),
                ),
            );
            report.insert(
                "closures".to_owned(),
                Value::List(
                    closures
                        .iter()
                        .map(sc_artifacts::ClosureReport::to_value)
                        .collect(),
                ),
            );
            report.insert(
                "fits".to_owned(),
                Value::List(
                    pattern
                        .fits
                        .iter()
                        .map(sc_artifacts::Fit::to_value)
                        .collect(),
                ),
            );
            let formulas = crate::family::formulas(&self.recipe, &solved);
            report.insert(
                "points".to_owned(),
                Value::List(crate::family::points_of(&described, &known, &formulas)),
            );
            reports.push(Value::Object(report));
            let mut member = BTreeMap::new();
            member.insert("size".to_owned(), Value::Text(size.name.clone()));
            member.insert(
                "pattern".to_owned(),
                sc_store::parse(&text).map_err(|error| at_size(error.to_string()))?,
            );
            family.push(Value::Object(member));
        }
        if let Some(target) = fields.get("path").and_then(Value::as_text) {
            let mut whole = BTreeMap::new();
            whole.insert("sample".to_owned(), Value::Text(sizes.sample.clone()));
            whole.insert("sizes".to_owned(), Value::List(family));
            let path = output_path(target).map_err(fail)?;
            self.base
                .set_file(path, Value::Object(whole).to_text())
                .map_err(|error| fail(error.to_string()))?;
        }
        let mut result = BTreeMap::new();
        result.insert("sample".to_owned(), Value::Text(sizes.sample));
        result.insert("sizes".to_owned(), Value::List(reports));
        Ok(Value::Object(result))
    }

    // Every length a session can name, at each size, each evaluated from the recipe with its closures holding.
    fn lengths_at_sizes(
        &self,
        step: usize,
        document: &BTreeMap<String, Value>,
        sizes: &crate::family::Sizes,
    ) -> Result<Vec<SizedLengths>, Failure> {
        let fail = |message: String| Failure::at(step, "grade", message);
        let mut at_sizes = Vec::with_capacity(sizes.list.len());
        for size in &sizes.list {
            let at_size = |message: String| fail(format!("size {}: {message}", size.name));
            let inputs = crate::family::inputs_at(&self.inputs, size).map_err(fail)?;
            let mut described = document.clone();
            described.insert("size".to_owned(), Value::Text(size.name.clone()));
            let solved = self
                .solved(step, &inputs, Some(&described))
                .map_err(|failure| at_size(failure.message))?;
            let evaluated = self
                .evaluated(step, &solved)
                .map_err(|failure| at_size(failure.message))?;
            at_sizes.push((size.name.clone(), known_lengths(&solved, &evaluated)));
        }
        Ok(at_sizes)
    }

    // What a table worked out from each size's own drawing says, or one a project holds. It changes nothing in the Design.
    fn grade_table(
        &self,
        step: usize,
        document: &BTreeMap<String, Value>,
        fields: &BTreeMap<String, Value>,
    ) -> Result<sc_grading::GradeTable, Failure> {
        let fail = |message: String| Failure::at(step, "grade", message);
        let read = |text: &str| -> Result<sc_grading::GradeTable, Failure> {
            let value = sc_store::parse(text).map_err(|error| fail(error.to_string()))?;
            sc_grading::GradeTable::from_value(&value).map_err(|error| fail(error.to_string()))
        };
        let table = if let Some(text) = fields.get("table_text").and_then(Value::as_text) {
            read(text)?
        } else if let Some(target) = fields.get("table").and_then(Value::as_text) {
            let path = sc_store::FilePath::new(target).map_err(|error| fail(error.to_string()))?;
            let bytes = self
                .base
                .file(&path)
                .ok_or_else(|| fail(format!("this project has no table at {target}")))?;
            read(core::str::from_utf8(bytes).map_err(|_| fail(format!("{target} is not text")))?)?
        } else {
            let sizes = crate::family::sizes_of(document).map_err(fail)?;
            let at_sizes = self.lengths_at_sizes(step, document, &sizes)?;
            crate::draft::derive_table(document, &at_sizes, &sizes.sample).map_err(fail)?
        };
        match fields.get("convention").and_then(Value::as_text) {
            Some(name) => sc_grading::Convention::named(name)
                .and_then(|convention| table.in_convention(convention))
                .map_err(|error| fail(error.to_string())),
            None => Ok(table),
        }
    }

    // Every size of a table, moved from the sample and rebuilt, with the recipe left out of it. Files are only written when nothing a table promised has been broken.
    fn grade(&mut self, step: usize, fields: &BTreeMap<String, Value>) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "grade", message);
        let document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to grade yet".to_owned()))?;
        let table = self.grade_table(step, &document, fields)?;
        let drawn_at = document.get("size").and_then(Value::as_text).unwrap_or("");
        if table.sample() != drawn_at {
            return Err(fail(format!(
                "the table's sample size is {}, and this draft is drawn at {drawn_at}",
                table.sample()
            )));
        }
        let known = self.lengths_for(step, Some(&document))?;
        let mut reports = Vec::with_capacity(table.sizes().len());
        let mut family = Vec::with_capacity(table.sizes().len());
        let mut conflicts = Vec::new();
        // What the recipe itself draws at each size, when the draft says what its sizes are.
        let by_recipe: BTreeMap<String, BTreeMap<String, i64>> =
            match crate::family::sizes_of(&document) {
                Ok(sizes) => self
                    .lengths_at_sizes(step, &document, &sizes)?
                    .into_iter()
                    .collect(),
                Err(_) => BTreeMap::new(),
            };
        let (mut quantities, mut findings, mut not_compared) = (Vec::new(), Vec::new(), Vec::new());
        for size in table.sizes() {
            let at_size = |message: String| fail(format!("size {size}: {message}"));
            let rebuilt = crate::draft::reconstruct(
                &known,
                &document,
                &table,
                size,
                (&self.design_text, &self.revision_text()),
            )
            .map_err(at_size)?;
            let walked = sc_artifacts::walk(&rebuilt.pattern)
                .map_err(|error| at_size(format!("the seam {}: {}", error.seam, error.message)))?;
            if let Some(at_size_lengths) = by_recipe.get(size) {
                let mut described = document.clone();
                described.insert("size".to_owned(), Value::Text(size.clone()));
                let regenerated = crate::draft::draft(
                    at_size_lengths,
                    &described,
                    &self.design_text,
                    &self.revision_text(),
                )
                .map_err(at_size)?;
                let (all, found) = crate::draft::compare_size(
                    size,
                    &table,
                    &document,
                    (&known, at_size_lengths),
                    &regenerated,
                    &rebuilt,
                    crate::draft::NUMERICAL,
                )
                .map_err(at_size)?;
                quantities.extend(all);
                findings.extend(found);
            } else {
                not_compared.push(Value::Text(size.clone()));
            }
            let text = sc_artifacts::to_canonical_text(&rebuilt.pattern);
            let words =
                |listed: &[String]| Value::List(listed.iter().cloned().map(Value::Text).collect());
            let mut report = BTreeMap::new();
            report.insert("size".to_owned(), Value::Text(size.clone()));
            report.insert(
                "canonical_sha256".to_owned(),
                Value::Text(sc_store::sha256_hex(text.as_bytes())),
            );
            report.insert(
                "walk".to_owned(),
                Value::List(
                    walked
                        .iter()
                        .map(sc_artifacts::WalkReport::to_value)
                        .collect(),
                ),
            );
            report.insert("unmentioned".to_owned(), words(&rebuilt.unmentioned));
            report.insert("unmatched".to_owned(), words(&rebuilt.unmatched));
            report.insert("notes".to_owned(), words(&rebuilt.notes));
            report.insert(
                "conflicts".to_owned(),
                Value::List(
                    rebuilt
                        .conflicts
                        .iter()
                        .map(crate::draft::Conflict::to_value)
                        .collect(),
                ),
            );
            conflicts.extend(rebuilt.conflicts.iter().cloned());
            reports.push(Value::Object(report));
            let mut member = BTreeMap::new();
            member.insert("size".to_owned(), Value::Text(size.clone()));
            member.insert(
                "pattern".to_owned(),
                sc_store::parse(&text).map_err(|error| at_size(error.to_string()))?,
            );
            family.push(Value::Object(member));
        }
        let asked_for_files = ["path", "rules_path", "rul"]
            .iter()
            .any(|name| fields.contains_key(*name));
        let count = |listed: &[Value]| Value::Int(i64::try_from(listed.len()).unwrap_or(i64::MAX));
        let mut equivalence = BTreeMap::new();
        equivalence.insert(
            "provenance".to_owned(),
            Value::Text(table.provenance().token().to_owned()),
        );
        equivalence.insert("classes".to_owned(), crate::draft::classes());
        equivalence.insert("compared".to_owned(), count(&quantities));
        equivalence.insert("not_compared".to_owned(), Value::List(not_compared));
        equivalence.insert("findings".to_owned(), Value::List(findings));
        if asked_for_files {
            if let Some(first) = conflicts.first() {
                return Err(fail(format!(
                    "the contour {} is declared fixed and comes to {} at size {}, against {} at the sample, so these files are not written",
                    first.contour, first.here, first.size, first.at_sample
                )));
            }
            for name in ["path", "equivalence_path", "rules_path", "rul"] {
                if let Some(target) = fields.get(name).and_then(Value::as_text) {
                    output_path(target).map_err(fail)?;
                }
            }
        }
        let mut files = Vec::new();
        let mut prepare = |target: &str, bytes: String| -> Result<(), Failure> {
            let path = output_path(target).map_err(fail)?;
            files.push((path, bytes.into_bytes()));
            Ok(())
        };
        if let Some(target) = fields.get("path").and_then(Value::as_text) {
            let mut whole = BTreeMap::new();
            whole.insert("sample".to_owned(), Value::Text(table.sample().to_owned()));
            whole.insert("sizes".to_owned(), Value::List(family));
            prepare(target, Value::Object(whole).to_text())?;
        }
        // Written whether or not anything differs, since a report that only appears when something is wrong says nothing when it is absent.
        if let Some(target) = fields.get("equivalence_path").and_then(Value::as_text) {
            let mut whole = equivalence.clone();
            whole.insert("quantities".to_owned(), Value::List(quantities));
            prepare(target, Value::Object(whole).to_text())?;
        }
        if let Some(target) = fields.get("rules_path").and_then(Value::as_text) {
            prepare(target, table.to_value().to_text())?;
        }
        if let Some(target) = fields.get("rul").and_then(Value::as_text) {
            let artifact = sc_grading::to_rul(&table).map_err(|error| fail(error.to_string()))?;
            prepare(target, artifact.text)?;
            prepare(&format!("{target}.record.json"), artifact.record)?;
        }
        self.base
            .set_files(files)
            .map_err(|error| fail(error.to_string()))?;
        let mut result = BTreeMap::new();
        result.insert("sample".to_owned(), Value::Text(table.sample().to_owned()));
        result.insert(
            "convention".to_owned(),
            Value::Text(table.convention().token().to_owned()),
        );
        result.insert(
            "provenance".to_owned(),
            Value::Text(table.provenance().token().to_owned()),
        );
        result.insert(
            "rules".to_owned(),
            Value::Int(i64::try_from(table.rules().len()).unwrap_or(i64::MAX)),
        );
        result.insert("sizes".to_owned(), Value::List(reports));
        result.insert("equivalence".to_owned(), Value::Object(equivalence));
        Ok(Value::Object(result))
    }

    // The smallest and largest sizes, rebuilt from a written file, and each checked with its own diagnostic rather than a clamped value. What reads the file here is this project's own engine, and the report says so.
    fn check_extremes(&mut self, step: usize) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "check_extremes", message);
        let document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to check yet".to_owned()))?;
        let sizes = crate::family::sizes_of(&document).map_err(fail)?;
        let at_sizes = self.lengths_at_sizes(step, &document, &sizes)?;
        let table =
            crate::draft::derive_table(&document, &at_sizes, &sizes.sample).map_err(fail)?;
        let written = sc_grading::to_rul(&table).map_err(|error| fail(error.to_string()))?;
        let file = sc_grading::from_rul(&written.text).map_err(|error| fail(error.to_string()))?;
        let received = table
            .as_read_from(&file)
            .map_err(|error| fail(error.to_string()))?;
        let known = self.lengths_for(step, Some(&document))?;
        crate::draft::draft(&known, &document, &self.design_text, &self.revision_text())
            .map_err(|reason| fail(format!("sample {}: {reason}", sizes.sample)))?;
        let mut checks = Vec::new();
        let (mut quantities, mut findings) = (Vec::new(), Vec::new());
        let ends: Vec<&(String, BTreeMap<String, i64>)> = match (at_sizes.first(), at_sizes.last())
        {
            (Some(first), Some(last)) if first.0 != last.0 => vec![first, last],
            (Some(only), _) => vec![only],
            _ => Vec::new(),
        };
        for (size, at_size) in ends {
            let at_this = |message: String| fail(format!("size {size}: {message}"));
            let rebuilt = match crate::draft::reconstruct(
                &known,
                &document,
                &received,
                size,
                (&self.design_text, &self.revision_text()),
            ) {
                Ok(rebuilt) => rebuilt,
                // It could not be drawn at all, which is the first thing wrong with it, so nothing later can be asked of it.
                Err(message) => {
                    checks.push(crate::draft::Check {
                        check: "offset_validity",
                        size: size.clone(),
                        class: "geometric",
                        verdict: "fails",
                        detail: message,
                    });
                    continue;
                }
            };
            checks.extend(
                crate::draft::checks_on(size, &document, at_size, &rebuilt.pattern)
                    .map_err(at_this)?,
            );
            let mut described = document.clone();
            described.insert("size".to_owned(), Value::Text(size.clone()));
            let regenerated = crate::draft::draft(
                at_size,
                &described,
                &self.design_text,
                &self.revision_text(),
            )
            .map_err(at_this)?;
            let (all, found) = crate::draft::compare_size(
                size,
                &received,
                &document,
                (&known, at_size),
                &regenerated,
                &rebuilt,
                crate::draft::FORMAT,
            )
            .map_err(at_this)?;
            quantities.extend(all);
            findings.extend(found);
        }
        let mut equivalence = BTreeMap::new();
        equivalence.insert("provenance".to_owned(), Value::Text("received".to_owned()));
        equivalence.insert("classes".to_owned(), crate::draft::classes());
        equivalence.insert(
            "compared".to_owned(),
            Value::Int(i64::try_from(quantities.len()).unwrap_or(i64::MAX)),
        );
        equivalence.insert("findings".to_owned(), Value::List(findings));
        let mut result = BTreeMap::new();
        result.insert(
            "through".to_owned(),
            Value::Text("a .rul file, read back by this project's own engine".to_owned()),
        );
        result.insert(
            "checks".to_owned(),
            Value::List(checks.iter().map(crate::draft::Check::to_value).collect()),
        );
        result.insert("equivalence".to_owned(), Value::Object(equivalence));
        Ok(Value::Object(result))
    }

    // One of the three ways grading travels, each its own file with its own record. A rule moves a net corner, so these put the net line on the layer a receiver reads, and say so.
    #[allow(clippy::too_many_lines)]
    fn export_graded(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "export_graded", message);
        let document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to export yet".to_owned()))?;
        let mode = match fields.get("mode").and_then(Value::as_text) {
            Some("base_plus_rules") => sc_artifacts::GradingMode::BasePlusRules,
            Some("embedded_rules") => sc_artifacts::GradingMode::EmbeddedRules,
            Some("all_contours") => sc_artifacts::GradingMode::AllContours,
            Some(other) => {
                return Err(fail(format!(
                    "no grading mode is named {other}: it is base_plus_rules, embedded_rules or all_contours, and there is no universal one"
                )))
            }
            None => {
                return Err(fail(
                    "export_graded names its mode: base_plus_rules, embedded_rules or all_contours"
                        .to_owned(),
                ))
            }
        };
        match fields.get("semantics").and_then(Value::as_text) {
            Some("sew_as_1") => {}
            Some("cut_as_1") => {
                return Err(fail(
                    "a rule moves a net corner, so a graded file needs the net line on the layer a receiver reads, which is sew_as_1. Allowances are generated downstream, and this says so in its record".to_owned(),
                ))
            }
            _ => {
                return Err(fail(
                    "a graded export names its semantics, and only sew_as_1 exists".to_owned(),
                ))
            }
        }
        let target = fields
            .get("path")
            .and_then(Value::as_text)
            .ok_or_else(|| fail("export_graded needs a path, without its extension".to_owned()))?
            .to_owned();
        // Which a receiver wants is a profile's to say. Until one does, a notch is drawn, because anything can read that.
        let notches = match fields.get("notch_encoding").and_then(Value::as_text) {
            None | Some("drawn") => sc_artifacts::NotchEncoding::Drawn,
            Some("coded") if mode == sc_artifacts::GradingMode::BasePlusRules => {
                return Err(fail(
                    "a coded notch is a point on the numbered convention's notch layer, and a named file has no such layer".to_owned(),
                ))
            }
            Some("coded") => sc_artifacts::NotchEncoding::Coded,
            Some(other) => {
                return Err(fail(format!(
                    "no notch encoding is named {other}: it is drawn or coded"
                )))
            }
        };
        let sizes = crate::family::sizes_of(&document).map_err(fail)?;
        let at_sizes = self.lengths_at_sizes(step, &document, &sizes)?;
        let table =
            crate::draft::derive_table(&document, &at_sizes, &sizes.sample).map_err(fail)?;
        let known = self.lengths_for(step, Some(&document))?;
        let drawn =
            crate::draft::draft(&known, &document, &self.design_text, &self.revision_text())
                .map_err(fail)?;
        if !drawn.repairs.is_empty() {
            let open: Vec<&str> = drawn
                .repairs
                .iter()
                .map(|repair| repair.carrier.as_str())
                .collect();
            return Err(fail(format!(
                "this drawing has references that need repair before it can be released: {}",
                open.join("; ")
            )));
        }
        for size in table.sizes() {
            let rebuilt = crate::draft::reconstruct(
                &known,
                &document,
                &table,
                size,
                (&self.design_text, &self.revision_text()),
            )
            .map_err(|message| fail(format!("size {size}: {message}")))?;
            if let Some(first) = rebuilt.conflicts.first() {
                return Err(fail(format!(
                    "the contour {} is declared fixed and comes to {} at size {}, against {} at the sample, so these files are not written",
                    first.contour, first.here, first.size, first.at_sample
                )));
            }
        }
        let flattening = sc_artifacts::Flattening {
            bound: 100,
            achieved: crate::draft::TOLERANCE + 1,
        };
        let (sample, paired) = crate::draft::without_mirrors(&drawn, &document).map_err(fail)?;
        let points = crate::draft::rule_points(&known, &document, &table).map_err(fail)?;
        let artifact = match mode {
            sc_artifacts::GradingMode::BasePlusRules => {
                sc_artifacts::write_base_plus_rules(&sample, &paired, &points, flattening)
            }
            sc_artifacts::GradingMode::EmbeddedRules => sc_artifacts::write_embedded_rules(
                &sample,
                &paired,
                &points,
                (table.sample(), table.name()),
                flattening,
                notches,
            ),
            sc_artifacts::GradingMode::AllContours => {
                let counts = crate::draft::curve_counts(&document, &at_sizes).map_err(fail)?;
                let mut nests = Vec::with_capacity(at_sizes.len());
                for (size, lengths) in &at_sizes {
                    let mut described = document.clone();
                    described.insert("size".to_owned(), Value::Text(size.clone()));
                    let drawn_here = crate::draft::draft(
                        lengths,
                        &described,
                        &self.design_text,
                        &self.revision_text(),
                    )
                    .map_err(|message| fail(format!("size {size}: {message}")))?;
                    nests.push((
                        size.clone(),
                        crate::draft::nest_at(lengths, &document, &drawn_here, &counts, &table)
                            .map_err(|message| fail(format!("size {size}: {message}")))?,
                    ));
                }
                sc_artifacts::write_all_contours(&sample, &paired, &nests, flattening, notches)
            }
        }
        .map_err(|error| fail(error.to_string()))?;
        let digest = sc_store::sha256_hex(artifact.text.as_bytes());
        let path = |suffix: &str| output_path(&format!("{target}{suffix}")).map_err(fail);
        let mut files = vec![
            (path(".dxf")?, artifact.text.into_bytes()),
            (path(".dxf.record.json")?, artifact.record.into_bytes()),
        ];
        // All contours carries no rules, so it has no table to go with it.
        if mode != sc_artifacts::GradingMode::AllContours {
            let rules = sc_grading::to_rul(&table).map_err(|error| fail(error.to_string()))?;
            files.push((path(".rul")?, rules.text.into_bytes()));
            files.push((path(".rul.record.json")?, rules.record.into_bytes()));
        }
        let written = files
            .iter()
            .map(|(path, _)| Value::Text(path.to_string()))
            .collect();
        self.base
            .set_files(files)
            .map_err(|error| fail(error.to_string()))?;
        let mut result = BTreeMap::new();
        result.insert("mode".to_owned(), Value::Text(mode.token().to_owned()));
        result.insert("target".to_owned(), Value::Text(mode.target().to_owned()));
        result.insert("dxf_sha256".to_owned(), Value::Text(digest));
        result.insert("files".to_owned(), Value::List(written));
        Ok(Value::Object(result))
    }

    // A person or an agent says where an orphaned reference goes, or that it is gone. Nothing else ever does.
    fn repair_reference(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "repair_reference", message);
        let mut document = self
            .document()
            .ok_or_else(|| fail("there is nothing drafted to repair yet".to_owned()))?;
        let retire = matches!(fields.get("retire"), Some(Value::Bool(true)));
        if let Some(seam) = fields.get("seam").and_then(Value::as_text) {
            let Some(Value::List(seams)) = document.get_mut("seams") else {
                return Err(fail(format!("no seam is named {seam}")));
            };
            let position = seams
                .iter()
                .position(|item| {
                    item.as_object()
                        .and_then(|item| item.get("name"))
                        .and_then(Value::as_text)
                        == Some(seam)
                })
                .ok_or_else(|| fail(format!("no seam is named {seam}")))?;
            if retire {
                seams.remove(position);
            } else {
                let side = fields.get("side").and_then(Value::as_text);
                let end = fields.get("end").and_then(Value::as_text);
                let (Some(side @ ("a" | "b")), Some(end @ ("from" | "to"))) = (side, end) else {
                    return Err(fail(
                        "repairing a seam says which side, a or b, and which end, from or to"
                            .to_owned(),
                    ));
                };
                let target = seams
                    .get_mut(position)
                    .and_then(object_of)
                    .and_then(|item| item.get_mut(side))
                    .and_then(object_of)
                    .ok_or_else(|| fail(format!("{seam} has no side {side}")))?;
                let held = match target.get_mut(end) {
                    Some(Value::Object(held)) => held,
                    Some(other) => {
                        *other = Value::Object(BTreeMap::new());
                        object_of(other).ok_or_else(|| fail("no such end".to_owned()))?
                    }
                    None => return Err(fail(format!("{seam} has no end {end}"))),
                };
                repoint(held, fields);
            }
        } else {
            let name = fields
                .get("piece")
                .and_then(Value::as_text)
                .ok_or_else(|| {
                    fail("a repair names a seam, or a piece and what is on it".to_owned())
                })?;
            let (list, carrier) = match (
                fields.get("notch").and_then(Value::as_text),
                fields.get("grade_point").and_then(Value::as_text),
            ) {
                (Some(notch), None) => ("notches", notch),
                (None, Some(point)) => ("grade_points", point),
                _ => {
                    return Err(fail(
                        "a repair on a piece names one notch or one grade_point".to_owned(),
                    ))
                }
            };
            let piece = piece_in(&mut document, name)
                .ok_or_else(|| fail(format!("no piece is named {name}")))?;
            let Some(Value::List(items)) = piece.get_mut(list) else {
                return Err(fail(format!("{name} has nothing named {carrier}")));
            };
            let position = items
                .iter()
                .position(|item| {
                    item.as_object()
                        .and_then(|item| item.get("name"))
                        .and_then(Value::as_text)
                        == Some(carrier)
                })
                .ok_or_else(|| fail(format!("{name} has nothing named {carrier}")))?;
            if retire {
                items.remove(position);
            } else {
                let held = items
                    .get_mut(position)
                    .and_then(object_of)
                    .ok_or_else(|| fail(format!("{name} has nothing named {carrier}")))?;
                repoint(held, fields);
            }
        }
        self.commit_edited(step, "repair_reference", document)
    }

    // What a change would do, computed on a copy, leaving the Design, its revision and its history exactly as they are.
    fn preview(&self, step: usize, fields: &BTreeMap<String, Value>) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "preview", message);
        let token = fields
            .get("token")
            .and_then(Value::as_text)
            .ok_or_else(|| fail("preview needs a token".to_owned()))?;
        let value = fields
            .get("um")
            .and_then(Value::as_int)
            .ok_or_else(|| fail("preview needs um".to_owned()))?;
        let value = Length::from_micrometres(value)
            .map_err(|error| Failure::at(step, "invalid_value", error.to_string()))?;
        let mut inputs = self.inputs.clone();
        let input = inputs
            .iter_mut()
            .find(|input| input.token == token)
            .ok_or_else(|| {
                Failure::at(step, "unknown_input", format!("no input is named {token}"))
            })?;
        input.value = value;
        let document = self.document();
        let inputs = self.solved(step, &inputs, document.as_ref())?;
        let garment = build(
            self.design,
            self.revision(),
            &inputs,
            &self.recipe,
            "",
            None,
        )
        .map_err(fail)?;
        let before = self.evaluate(step)?;
        let after = evaluate_design(garment.inputs(), step)?;
        let (Value::List(old), Value::List(new)) = (&before, &after) else {
            return Err(fail("a recipe evaluates to a list".to_owned()));
        };
        let changed: Vec<Value> = new
            .iter()
            .filter(|binding| !old.contains(binding))
            .cloned()
            .collect();
        let mut result = BTreeMap::new();
        result.insert("changed".to_owned(), Value::List(changed));
        result.insert("committed".to_owned(), Value::Bool(false));
        Ok(Value::Object(result))
    }

    fn evaluate(&self, step: usize) -> Result<Value, Failure> {
        let document = self.document();
        let inputs = self.solved(step, &self.inputs, document.as_ref())?;
        self.evaluated(step, &inputs)
    }

    // The bus's own Design for the inputs it holds, and any other values through a copy of it that nothing else sees.
    fn evaluated(&self, step: usize, inputs: &[Input]) -> Result<Value, Failure> {
        if inputs == self.inputs {
            return evaluate_design(self.bus.state().inputs(), step);
        }
        self.tried(step, inputs, &self.recipe)
    }

    fn tried(&self, step: usize, inputs: &[Input], recipe: &str) -> Result<Value, Failure> {
        let garment = build(self.design, self.revision(), inputs, recipe, "", None)
            .map_err(|message| Failure::at(step, "recipe", message))?;
        evaluate_design(garment.inputs(), step)
    }

    // What the inputs a description's fits vary come to. Solved again whenever it is needed, because it depends on nothing but the inputs, the recipe and the description, and the Design holds those.
    fn solved(
        &self,
        step: usize,
        from: &[Input],
        description: Option<&BTreeMap<String, Value>>,
    ) -> Result<Vec<Input>, Failure> {
        self.solved_with_recipe(step, from, description, &self.recipe)
    }

    fn solved_with_recipe(
        &self,
        step: usize,
        from: &[Input],
        description: Option<&BTreeMap<String, Value>>,
        recipe: &str,
    ) -> Result<Vec<Input>, Failure> {
        let mut inputs = from.to_vec();
        let Some(description) = description else {
            return Ok(inputs);
        };
        let Some(listed) = description.get("fits").and_then(Value::as_list) else {
            return Ok(inputs);
        };
        // Few answers are in use at once: the design as it is, and what a preview would make it.
        const KEPT: usize = 8;
        let key = format!(
            "{from:?}|{}|{}",
            recipe,
            Value::Object(description.clone()).to_text()
        );
        if let Some(answer) = self.fits_solved.borrow().get(&key) {
            return Ok(answer.clone());
        }
        let fail = |message: String| Failure::at(step, "fit", message);
        // A closure has to hold at the answer. It need not hold at every value tried on the way there.
        let recipe = without_asserts(recipe);
        for item in listed {
            let item = item
                .as_object()
                .ok_or_else(|| fail("a fit must be an object".to_owned()))?;
            let text = |name: &str| {
                item.get(name)
                    .and_then(Value::as_text)
                    .ok_or_else(|| fail(format!("a fit names its {name}")))
            };
            let (vary, seam) = (text("vary")?, text("seam")?);
            let at = inputs
                .iter()
                .position(|input| input.token == vary)
                .ok_or_else(|| fail(format!("a fit varies {vary}, and no input has that name")))?;
            let known = known_lengths(&inputs, &self.tried(step, &inputs, &recipe)?);
            let Some([low, high]) = item.get("between").and_then(Value::as_list) else {
                return Err(fail(format!(
                    "a fit of {vary} says between which two lengths"
                )));
            };
            let bound = |value: &Value| {
                let name = value
                    .as_text()
                    .ok_or_else(|| fail(format!("a fit of {vary} names its two lengths")))?;
                known
                    .get(name)
                    .copied()
                    .ok_or_else(|| fail(format!("no length is named {name}")))
            };
            let range = (bound(low)?, bound(high)?);
            let base = inputs.clone();
            let mut gap = |value: i64| -> Result<Option<i64>, String> {
                let mut trial = base.clone();
                if let Some(input) = trial.get_mut(at) {
                    input.value =
                        Length::from_micrometres(value).map_err(|error| error.to_string())?;
                }
                let evaluated = self
                    .tried(step, &trial, &recipe)
                    .map_err(|failure| failure.message)?;
                crate::draft::seam_gap(&known_lengths(&trial, &evaluated), description, seam)
            };
            let found = crate::draft::solve_fit((vary, seam), range, &mut gap).map_err(fail)?;
            if let (Some(value), Some(input)) = (found, inputs.get_mut(at)) {
                input.value =
                    Length::from_micrometres(value).map_err(|error| fail(error.to_string()))?;
            }
        }
        let mut kept = self.fits_solved.borrow_mut();
        if kept.len() >= KEPT {
            kept.clear();
        }
        kept.insert(key, inputs.clone());
        Ok(inputs)
    }

    // Every length a session can name, as the Design is drawn now.
    fn lengths(&self, step: usize) -> Result<BTreeMap<String, i64>, Failure> {
        self.lengths_for(step, self.document().as_ref())
    }

    // Every length a session can name for this description: the inputs, the recipe's bindings, and `zero`.
    fn lengths_for(
        &self,
        step: usize,
        description: Option<&BTreeMap<String, Value>>,
    ) -> Result<BTreeMap<String, i64>, Failure> {
        let inputs = self.solved(step, &self.inputs, description)?;
        Ok(known_lengths(&inputs, &self.evaluated(step, &inputs)?))
    }

    // How to draw it, held by the Design, so an edit to it has a revision, an actor and an undo. The drawing itself is derived and is never saved.
    fn document(&self) -> Option<BTreeMap<String, Value>> {
        self.current_draft().map(|(document, _)| document)
    }

    fn current_draft(&self) -> Option<(BTreeMap<String, Value>, bool)> {
        let state = self.bus.state();
        crate::draft::current_document(
            &state.definition().drafting,
            state.authored_draft_pieces(),
            state.inputs().structure().pieces().pieces(),
        )
    }

    fn saved_document(project: &Project) -> Result<Option<SavedDraft>, String> {
        let path = FilePath::new("draft.json").map_err(|error| error.to_string())?;
        let Some(bytes) = project.file(&path) else {
            return Ok(None);
        };
        let text = String::from_utf8_lossy(bytes).into_owned();
        let Value::Object(document) = sc_store::parse(&text).map_err(|error| error.to_string())?
        else {
            return Err("draft.json must hold an object".to_owned());
        };
        Ok(Some(SavedDraft { text, document }))
    }

    // The first drawing starts the design's own history: it is part of creating the design, so it takes no revision, and what came before it cannot be undone past it.
    fn install_document(
        &mut self,
        step: usize,
        text: &str,
        pieces: Vec<AuthoredDraftPiece>,
        structural: Option<DraftModel>,
    ) -> Result<(), Failure> {
        let fail = |message: String| Failure::at(step, "draft", message);
        let maximum = self
            .bus
            .maximum_issued_revision()
            .ok_or_else(|| fail("this bus has no journal".to_owned()))?
            .clone();
        let sequence = self
            .bus
            .audit_sequence()
            .ok_or_else(|| fail("this bus has no journal".to_owned()))?
            .clone();
        let garment = build(
            self.design,
            self.revision(),
            &self.inputs,
            &self.recipe,
            text,
            Some(pieces),
        )
        .map_err(fail)?;
        let garment = match structural {
            Some(model) => restore_draft_model(garment, model).map_err(fail)?,
            None => garment,
        };
        let mut bus = new_bus(
            garment,
            self.design,
            self.actor,
            self.identities,
            &self.authorities,
            vec![],
        )
        .map_err(fail)?;
        bus.resume_issuance(maximum, sequence)
            .map_err(|error| fail(error.to_string()))?;
        self.bus = bus;
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }

    // Validate the same identities the drawing and its committed source will use.
    fn prepare_document(
        &self,
        step: usize,
        document: BTreeMap<String, Value>,
    ) -> Result<PreparedDraft, Failure> {
        let previous = self.document();
        let fail = |error| Failure::at(step, "draft", error);
        let saved = if previous.is_none() && project_design(&self.base) == Some(self.design) {
            Self::saved_document(&self.base).map_err(fail)?
        } else {
            None
        };
        let binding_source = if let Some(saved) = &saved {
            crate::draft::validate_draft_ids(&saved.document, self.design, self.next_id)
                .map_err(fail)?;
            Some(&saved.document)
        } else {
            previous.as_ref()
        };
        let mut next_id = self.next_id;
        let document = crate::draft::bind_draft_ids(document, binding_source, || {
            self.identities
                .issue(&mut next_id)
                .map_err(|error| error.to_string())
        })
        .map_err(|error| match error {
            DraftBindingError::DuplicatePiece(name) => Failure::at(
                step,
                "duplicate_piece",
                format!("more than one piece is named {name}"),
            )
            .with_field("pieces"),
            DraftBindingError::Invalid(message) => fail(message),
        })?;
        let changed = previous.as_ref() != Some(&document);
        Ok(PreparedDraft {
            document,
            next_id,
            changed,
        })
    }

    fn commit_document(
        &mut self,
        step: usize,
        candidate: &PreparedDraft,
        drawing: &Drawing,
    ) -> Result<(), Failure> {
        if !candidate.changed {
            return Ok(());
        }
        let text = Value::Object(candidate.document.clone()).to_text();
        let pieces = crate::draft::authored_draft_pieces(&candidate.document)
            .map_err(|error| Failure::at(step, "draft", error))?;
        let base = self.bus.state();
        let canonical = base.inputs().inputs();
        let structural = drawing.model(&candidate.document, base, canonical).ok();
        let mut next_id = candidate.next_id;
        if base.definition().drafting.is_empty() {
            self.install_document(step, &text, pieces, structural)?;
            self.next_id = next_id;
            return Ok(());
        }
        let change = match structural {
            Some(model) => draft_model_change(text, pieces, model),
            None if has_draft_model(base) => {
                let cleared = crate::draft::clear_draft_model(base, canonical)
                    .map_err(|message| Failure::at(step, "draft", message))?;
                draft_model_change(text, pieces, cleared)
            }
            None => ChangeDrafting::with_draft_pieces(text, pieces),
        };

        let exhausted = |reason: IdError| Failure::at(step, "refused", reason.to_string());
        let mut issue = || self.identities.issue(&mut next_id).map_err(exhausted);
        let group_id = CommandGroupId::from_entity_id(issue()?);
        let key = CommandIdempotencyKey::from_entity_id(issue()?);
        let context = CommandMutationContext::new(
            self.design,
            self.actor,
            self.revision(),
            key,
            Some(group_id),
        );
        let payload = MutationPayload::ChangeDrafting(change);
        let group =
            CommandMutationGroup::new(group_id, vec![CommandMutation::new(context, payload)])
                .map_err(|error| Failure::at(step, "refused", error.to_string()))?;
        let accepted = self
            .bus
            .commit_group(&group)
            .map_err(|error| Failure::command_commit(step, error))?;
        self.next_id = next_id;
        self.record_edit(group, accepted.entry().commit().history());
        self.pattern = None;
        Ok(())
    }

    // A step naming its pieces draws those, and they become how the design is drawn. One naming none draws what the design holds.
    fn draft(&mut self, step: usize, fields: &BTreeMap<String, Value>) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "draft", message);
        let candidate = if fields.contains_key("pieces") {
            let mut own = fields.clone();
            own.remove("do");
            Some(self.prepare_document(step, own)?)
        } else {
            None
        };
        let saved = if candidate.is_none() {
            self.document()
        } else {
            None
        };
        let description = candidate
            .as_ref()
            .map(|candidate| &candidate.document)
            .or(saved.as_ref())
            .ok_or_else(|| {
                fail("a draft names its pieces, and this project has saved none".to_owned())
            })?;
        let known = self.lengths_for(step, Some(description))?;
        // Refused here, before anything changes, if it cannot be drawn.
        let prospective = crate::draft::drawing(
            &known,
            description,
            &self.design_text,
            &self.revision_text(),
            None,
        )
        .map_err(fail)?;
        crate::draft::assembly_layers(description)
            .map_err(|error| Failure::at(step, "layer_index_invalid", error))?;
        declared_material_scope(&prospective.pattern, description)
            .map_err(|error| Failure::at(step, "release_material_scope_invalid", error))?;
        quote_issue(description)
            .map_err(|error| Failure::at(step, "quote_issue_invalid", error))?;
        if let Some(candidate) = &candidate {
            declared_ease_scope(&prospective.pattern, description, &self.inputs, || {
                Ok(&known)
            })
            .map_err(|error| Failure::at(step, "release_ease_scope_invalid", error))?;
            declared_cut_scope(&prospective.pattern, description, |piece, edge| {
                crate::draft::check_fold_edge(
                    &known,
                    description,
                    &prospective.pattern,
                    piece,
                    edge,
                )
            })
            .map_err(|error| Failure::at(step, "release_cut_scope_invalid", error))?;
            check_attachments(&prospective.pattern, description)
                .map_err(|error| Failure::at(step, "release_sewing_scope_invalid", error))?;
            notion_scope(&prospective.pattern, description, || Ok(&known))
                .map_err(|error| Failure::at(step, "release_notions_scope_invalid", error))?;
            self.commit_document(step, candidate, &prospective)?;
        }
        let mut pattern = prospective.pattern;
        pattern.revision = self.revision_text();
        let text = sc_artifacts::to_canonical_text(&pattern);
        let digest = sc_store::sha256_hex(text.as_bytes());
        let pieces = pattern
            .pieces
            .iter()
            .map(|piece| Value::Text(piece.name.clone()))
            .collect();
        self.pattern = Some(pattern);
        let mut record = BTreeMap::new();
        if let Some(drawn) = &self.pattern {
            if !drawn.fits.is_empty() {
                record.insert(
                    "fits".to_owned(),
                    Value::List(drawn.fits.iter().map(sc_artifacts::Fit::to_value).collect()),
                );
            }
        }
        record.insert("canonical_sha256".to_owned(), Value::Text(digest));
        record.insert("pieces".to_owned(), Value::List(pieces));
        Ok(Value::Object(record))
    }

    // Writes one artifact of the drafted pattern into the project, with its record beside it. The next save lands them.
    fn export_pattern(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "export_pattern", message);
        let pattern = self
            .pattern
            .as_ref()
            .ok_or_else(|| fail("export_pattern needs a draft first".to_owned()))?;
        let format = fields
            .get("format")
            .and_then(Value::as_text)
            .ok_or_else(|| fail("export_pattern needs a format".to_owned()))?;
        let target = fields
            .get("path")
            .and_then(Value::as_text)
            .ok_or_else(|| fail("export_pattern needs a path".to_owned()))?;
        // The canonical form is how a drawing is inspected, and it lists what is open. A cutting file is a release, and a notch nobody placed would be missing from it without a word.
        if format != "canonical" && !pattern.repairs.is_empty() {
            let open: Vec<&str> = pattern
                .repairs
                .iter()
                .map(|repair| repair.carrier.as_str())
                .collect();
            return Err(fail(format!(
                "this drawing has references that need repair before it can be released: {}",
                open.join("; ")
            )));
        }
        let (bytes, record): (Vec<u8>, Option<String>) = match format {
            "canonical" => (sc_artifacts::to_canonical_text(pattern).into_bytes(), None),
            "dxf" => {
                let semantics = match fields.get("semantics").and_then(Value::as_text) {
                    Some("cut_as_1") => sc_artifacts::LineSemantics::CutAsCut,
                    Some("sew_as_1") => sc_artifacts::LineSemantics::SewAsCut,
                    // A profile chooses this, and there is no default.
                    _ => {
                        return Err(fail(
                            "a dxf export names its semantics: cut_as_1 or sew_as_1".to_owned(),
                        ))
                    }
                };
                let flattening = sc_artifacts::Flattening {
                    bound: 100,
                    achieved: crate::draft::TOLERANCE + 1,
                };
                let artifact = sc_artifacts::write_dxf(pattern, semantics, flattening)
                    .map_err(|error| fail(error.to_string()))?;
                (artifact.text.into_bytes(), Some(artifact.record))
            }
            "profile_dxf_draft" => {
                let artifact = self.export_profile_dxf_draft(step, fields, target)?;
                (artifact.text.into_bytes(), Some(artifact.record))
            }
            "profile_hpgl_draft" => {
                let fail = |message: &str| Failure::at(step, "profile_hpgl_draft", message);
                let roll_width = fields
                    .get("roll_width_um")
                    .and_then(Value::as_int)
                    .ok_or_else(|| fail("give the plotter roll width in whole micrometres"))?;
                let request =
                    self.read_factory_draft(step, fields, target, "profile_hpgl_draft")?;
                let artifact =
                    self.prepare_profile_hpgl(step, request, roll_width, ArtifactStage::Draft)?;
                (artifact.text.into_bytes(), Some(artifact.record))
            }
            "pdf" | "profile_pdf_preview" => {
                let layout = pdf_layout(fields).ok_or_else(|| {
                    fail(
                        "a pdf export names its layout: a0, a0_tiled, a3_tiled or a4_tiled"
                            .to_owned(),
                    )
                })?;
                let artifact = if format == "profile_pdf_preview" {
                    let request =
                        self.read_factory_draft(step, fields, target, "profile_pdf_preview")?;
                    Self::prepare_profile_pdf(
                        step,
                        request,
                        pattern,
                        layout,
                        ArtifactStage::Preview,
                        sc_artifacts::PdfConstruction {
                            folds: &BTreeMap::new(),
                            zippers: &[],
                            hooks_and_bars: &[],
                            buttons: &[],
                            cut_labels: &BTreeMap::new(),
                        },
                    )?
                } else {
                    sc_artifacts::write_pdf(pattern, layout)
                        .map_err(|error| fail(error.to_string()))?
                };
                (artifact.bytes, Some(artifact.record))
            }
            other => return Err(fail(format!("no format is named {other}"))),
        };
        let digest = sc_store::sha256_hex(&bytes);
        let path = output_path(target).map_err(fail)?;
        let companion = record
            .map(|record| {
                FilePath::new(&format!("{target}.record.json")).map(|path| (path, record))
            })
            .transpose()
            .map_err(|error| fail(error.to_string()))?;
        self.base
            .set_file(path, bytes)
            .map_err(|error| fail(error.to_string()))?;
        if let Some((beside, record)) = companion {
            self.base
                .set_file(beside, record)
                .map_err(|error| fail(error.to_string()))?;
        }
        Ok(Value::Text(digest))
    }

    fn select_factory_profile<'a>(
        step: usize,
        fields: &'a BTreeMap<String, Value>,
        format: &'static str,
        output: Option<&str>,
    ) -> Result<FactoryProfileSelection<'a>, Failure> {
        let fail = |message: String| Failure::at(step, format, message);
        let request = fields
            .get("factory_profile")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                fail(if output.is_some() {
                    "a profile draft needs a factory_profile object".to_owned()
                } else {
                    "the production check needs a factory_profile object".to_owned()
                })
            })?;
        let text = |name| {
            request
                .get(name)
                .and_then(Value::as_text)
                .ok_or_else(|| fail(format!("factory_profile.{name} must be text")))
        };
        let path = FilePath::new(text("path")?).map_err(|error| fail(error.to_string()))?;
        if let Some(output) = output {
            let companion = format!("{output}.record.json");
            for protected in [path.as_str(), sc_profiles::EVIDENCE_LEDGER_PATH] {
                if [output, companion.as_str()].contains(&protected) {
                    return Err(fail(
                        "the draft cannot replace its Factory Profile or evidence ledger"
                            .to_owned(),
                    ));
                }
            }
        }
        let pin = SelectedProfilePin::new(SelectedProfilePinDefinition {
            profile_id: text("profile_id")?.to_owned(),
            schema_version: text("schema_version")?.to_owned(),
            content_version: text("content_version")?.to_owned(),
        })
        .map_err(|error| fail(error.to_string()))?;
        Ok(FactoryProfileSelection {
            fields: request,
            pin,
            path,
        })
    }

    fn read_factory_draft<'a>(
        &self,
        step: usize,
        fields: &'a BTreeMap<String, Value>,
        output: &str,
        format: &'static str,
    ) -> Result<FactoryDraftRequest<'a>, Failure> {
        let fail = |message: String| Failure::at(step, format, message);
        let FactoryProfileSelection {
            fields: request,
            pin,
            path: source,
        } = Self::select_factory_profile(step, fields, format, Some(output))?;
        let bytes = self.base.file(&source).ok_or_else(|| {
            fail(format!(
                "the project contains no Factory Profile at {source}"
            ))
        })?;
        let contents = std::str::from_utf8(bytes).map_err(|error| fail(error.to_string()))?;
        let contents = sc_store::parse(contents).map_err(|error| fail(error.to_string()))?;
        let refusals = |errors: Vec<Refusal>| {
            fail(
                errors
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        };
        let ledger = EvidenceLedger::load(&self.base).map_err(refusals)?;
        let profile = Profile::read_with_ledger(&contents, &ledger).map_err(refusals)?;
        Ok(FactoryDraftRequest {
            fields: request,
            pin,
            profile,
            cut_labels: None,
        })
    }

    fn export_profile_dxf_draft(
        &self,
        step: usize,
        fields: &BTreeMap<String, Value>,
        output: &str,
    ) -> Result<sc_artifacts::DxfArtifact, Failure> {
        let request = self.read_factory_draft(step, fields, output, "profile_dxf_draft")?;
        self.prepare_named_dxf(step, request, ArtifactStage::Draft)
    }

    fn check_profile_release(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<ProductionCheck, Failure> {
        const COMMAND: &str = "check_profile_release";
        let target = match fields.get("target").and_then(Value::as_text) {
            Some(
                target @ (sc_artifacts::TARGET
                | sc_artifacts::HPGL_TARGET
                | sc_artifacts::PDF_TARGET),
            ) => target,
            _ => {
                return Err(Failure::at(
                    step,
                    "release_target_unsupported",
                    "select dxf-aama-named, plt or pdf-a0 for this production check",
                ))
            }
        };
        let request = Self::select_factory_profile(step, fields, COMMAND, None)?;
        if request
            .fields
            .get("notch_context")
            .is_some_and(|context| context.as_text() != Some("production"))
        {
            return Err(Failure::at(
                step,
                "release_notch_context_invalid",
                "the production check uses production notch dimensions",
            ));
        }
        let profile = Profile::read_saved(&mut self.store, &request.path)
            .map_err(|error| Failure::profile(step, &error))?
            .ok_or_else(|| {
                Failure::at(
                    step,
                    "release_profile_unsaved",
                    "save the selected Factory Profile edition before checking production inputs",
                )
            })?;
        let digest = profile.content_digest();
        let pattern = self.pattern.as_ref().ok_or_else(|| {
            Failure::at(step, COMMAND, "the production check needs a draft first")
        })?;
        require_release_references(pattern).map_err(|error| Failure::profile(step, &error))?;
        let invalid = |message| Failure::at(step, "release_cut_scope_invalid", message);
        let description = self.document().ok_or_else(|| {
            invalid("a production drawing needs its current cut instructions".to_owned())
        })?;
        let known = OnceCell::new();
        let evaluated_lengths = || {
            known
                .get_or_init(|| {
                    self.lengths_for(step, Some(&description))
                        .map_err(|error| error.message)
                })
                .as_ref()
                .map_err(Clone::clone)
        };
        let cut = declared_cut_scope(pattern, &description, |piece, edge| {
            crate::draft::check_fold_edge(evaluated_lengths()?, &description, pattern, piece, edge)
        })
        .map_err(invalid)?;
        let cut_labels = cut.as_ref().map(|plan| &plan.labels);
        if let Some((piece, _)) = cut_labels.and_then(|labels| {
            labels
                .iter()
                .find(|(_, label)| !label.bytes().all(|byte| matches!(byte, b' '..=b'~')))
        }) {
            return Err(invalid(format!("give {piece} a printable ASCII cut label")));
        }
        let request = FactoryDraftRequest {
            fields: request.fields,
            pin: request.pin,
            profile,
            cut_labels,
        };
        let stage = ArtifactStage::Production;
        let (path, artifact, record) = match target {
            sc_artifacts::HPGL_TARGET => {
                let roll_width = fields
                    .get("roll_width_um")
                    .and_then(Value::as_int)
                    .filter(|width| *width > 0)
                    .ok_or_else(|| {
                        Failure::at(
                            step,
                            "release_roll_width_required",
                            "give a positive usable roll_width_um in whole micrometres",
                        )
                    })?;
                let plot = self.prepare_profile_hpgl(step, request, roll_width, stage)?;
                ("artifacts/pattern.plt", plot.text.into_bytes(), plot.record)
            }
            sc_artifacts::PDF_TARGET => {
                let layout = pdf_layout(fields).ok_or_else(|| {
                    Failure::at(
                        step,
                        "release_pdf_layout_required",
                        "give a PDF layout of a0, a0_tiled, a3_tiled or a4_tiled",
                    )
                })?;
                let notions = notion_scope(pattern, &description, evaluated_lengths)
                    .map_err(|error| Failure::at(step, "release_notions_scope_invalid", error))?;
                let empty_folds = BTreeMap::new();
                let empty_labels = BTreeMap::new();
                let construction = sc_artifacts::PdfConstruction {
                    folds: cut.as_ref().map_or(&empty_folds, |plan| &plan.folds),
                    zippers: notions
                        .as_ref()
                        .map_or(&[], |scope| scope.zippers.as_slice()),
                    hooks_and_bars: notions
                        .as_ref()
                        .map_or(&[], |scope| scope.hooks_and_bars.as_slice()),
                    buttons: notions
                        .as_ref()
                        .map_or(&[], |scope| scope.buttons.as_slice()),
                    cut_labels: cut_labels.unwrap_or(&empty_labels),
                };
                let pdf =
                    Self::prepare_profile_pdf(step, request, pattern, layout, stage, construction)?;
                ("artifacts/pattern.pdf", pdf.bytes, pdf.record)
            }
            _ => {
                let dxf = self.prepare_named_dxf(step, request, stage)?;
                ("artifacts/pattern.dxf", dxf.text.into_bytes(), dxf.record)
            }
        };
        let mut record =
            production_policy_fields(&record).map_err(|error| Failure::profile(step, &error))?;
        if target == sc_artifacts::TARGET {
            if let Some(labels) = cut_labels.filter(|labels| !labels.is_empty()) {
                record.insert(
                    "cut_labels".to_owned(),
                    Value::Object(
                        labels
                            .iter()
                            .map(|(name, label)| (name.clone(), Value::Text(label.clone())))
                            .collect(),
                    ),
                );
            }
        }
        record.insert("profile_content_sha256".to_owned(), Value::Text(digest));
        let companion = Value::Object(record.clone()).to_text();
        let members = BTreeMap::from([
            (path.to_owned(), artifact),
            (format!("{path}.record.json"), companion.into_bytes()),
        ]);
        Ok(ProductionCheck {
            policy: record,
            members,
        })
    }

    fn preview_release_manifest(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let checked = self.check_profile_release(step, fields)?;
        self.release_manifest_for(step, core::slice::from_ref(&checked))
    }

    fn release_manifest_for(
        &self,
        step: usize,
        checks: &[ProductionCheck],
    ) -> Result<Value, Failure> {
        let fail = |message| Failure::at(step, "preview_release_manifest", message);
        let drawing = self
            .pattern
            .as_ref()
            .ok_or_else(|| fail("the manifest preview needs a draft"))?;
        let description = self
            .document()
            .ok_or_else(|| fail("the manifest preview needs a current drawing description"))?;
        let size_set = declared_size_scope(drawing, &description, &self.inputs)
            .map_err(|error| Failure::at(step, "release_size_scope_invalid", error))?;
        let materials = declared_material_scope(drawing, &description)
            .map_err(|error| Failure::at(step, "release_material_scope_invalid", error))?;
        let known = OnceCell::new();
        let evaluated_lengths = || {
            known
                .get_or_init(|| {
                    self.lengths_for(step, Some(&description))
                        .map_err(|error| error.message)
                })
                .as_ref()
                .map_err(Clone::clone)
        };
        let ease_set = declared_ease_scope(drawing, &description, &self.inputs, evaluated_lengths)
            .map_err(|error| Failure::at(step, "release_ease_scope_invalid", error))?;
        let cut_plan = declared_cut_scope(drawing, &description, |piece, edge| {
            crate::draft::check_fold_edge(evaluated_lengths()?, &description, drawing, piece, edge)
        })
        .map_err(|error| Failure::at(step, "release_cut_scope_invalid", error))?
        .map(|scope| scope.declaration);
        let sewing_accounts = sewing_scope(drawing, &description)
            .map_err(|error| Failure::at(step, "release_sewing_scope_invalid", error))?;
        let notions = notion_scope(drawing, &description, evaluated_lengths)
            .map_err(|error| Failure::at(step, "release_notions_scope_invalid", error))?
            .map(|scope| scope.declaration);
        Ok(manifest_preview(
            checks,
            drawing,
            self.measurement_records(),
            &self.recipe,
            &self.bus.state().definition().drafting,
            ManifestScope {
                size_set,
                ease_set,
                materials,
                cut_plan,
                sewing_accounts,
                notions,
            },
        ))
    }

    fn preview_quote_pack(
        &self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        if fields
            .keys()
            .any(|field| !matches!(field.as_str(), "do" | "order_quantities"))
        {
            return Err(Failure::at(
                step,
                "invalid_input",
                "the quote pack only accepts order_quantities",
            ));
        }
        let drawing = self.pattern.as_ref().ok_or_else(|| {
            Failure::at(
                step,
                "no_drawing",
                "the quote pack preview needs a current draft",
            )
        })?;
        let description = self.document().ok_or_else(|| {
            Failure::at(
                step,
                "no_drawing",
                "the quote pack preview needs a current drawing description",
            )
        })?;
        let order_quantities = fields
            .get("order_quantities")
            .map(|counts| quote_order_quantities(counts, &description))
            .transpose()
            .map_err(|error| {
                Failure::at(step, "invalid_input", error).with_field("order_quantities")
            })?;
        let materials = declared_material_scope(drawing, &description)
            .map_err(|error| Failure::at(step, "release_material_scope_invalid", error))?;
        let measurements = quote_pom_chart(drawing, &description, |size| {
            let inputs = crate::family::inputs_at(&self.inputs, size)?;
            let mut described = description.clone();
            described.insert("size".to_owned(), Value::Text(size.name.clone()));
            let solved = self
                .solved(step, &inputs, Some(&described))
                .map_err(|failure| failure.message)?;
            let evaluated = self
                .evaluated(step, &solved)
                .map_err(|failure| failure.message)?;
            Ok((inputs, known_lengths(&solved, &evaluated)))
        })
        .map_err(|error| Failure::at(step, "quote_pom_scope_invalid", error))?;
        let sewing = quote_stitch_scope(drawing, &description)
            .map_err(|error| Failure::at(step, "quote_sewing_scope_invalid", error))?;
        let lengths = self.lengths_for(step, Some(&description))?;
        let allowances = crate::draft::seam_allowances(&lengths, &description, drawing)
            .map_err(|error| Failure::at(step, "quote_allowance_scope_invalid", error))?;
        let notions = notion_scope(drawing, &description, || Ok(&lengths))
            .map_err(|error| Failure::at(step, "release_notions_scope_invalid", error))?
            .map(|scope| scope.declaration);
        let issue = quote_issue(&description)
            .map_err(|error| Failure::at(step, "quote_issue_invalid", error))?;
        Ok(quote_inventory(
            drawing,
            &self.bus.state().definition().drafting,
            QuoteScope {
                materials,
                measurements,
                sewing,
                seam_allowances: allowances,
                notions,
                issue,
                order_quantities,
            },
        ))
    }

    fn export_quote_pack(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let report = self.preview_quote_pack(step, fields)?;
        let quote = report.as_object().ok_or_else(|| {
            Failure::at(
                step,
                "quote_pack_invalid",
                "the checked quote is missing its report",
            )
        })?;
        if quote.get("package_completeness").and_then(Value::as_text) != Some("passed") {
            let blockers = quote
                .get("blocking_fields")
                .and_then(Value::as_list)
                .unwrap_or_default()
                .iter()
                .filter_map(Value::as_text)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(Failure::at(
                step,
                "quote_pack_blocked",
                format!("The quote still needs {blockers}."),
            )
            .with_field("blocking_fields"));
        }
        let bytes = report.to_text().into_bytes();
        let digest = sc_store::sha256_hex(&bytes);
        let document = render_quote_document(quote, &digest)
            .map_err(|error| Failure::at(step, "quote_document", error))?
            .into_bytes();
        let document_digest = sc_store::sha256_hex(&document);
        let relative = format!("exports/quote-{digest}.json");
        let document_relative = format!("exports/quote-{digest}.html");
        let mut pending = Vec::new();
        for (relative, bytes) in [(&relative, bytes), (&document_relative, document)] {
            let path = FilePath::new(relative)
                .map_err(|error| Failure::at(step, "quote_pack_path", error.to_string()))?;
            match self.base.file(&path) {
                Some(existing) if existing != bytes.as_slice() => {
                    return Err(Failure::at(
                        step,
                        "quote_pack_conflict",
                        format!("{relative} already holds different quote bytes."),
                    )
                    .with_field("path"));
                }
                Some(_) => {}
                None => pending.push((path, bytes)),
            }
        }
        self.base
            .set_files(pending)
            .map_err(|error| Failure::at(step, "quote_pack_write", error.to_string()))?;
        Ok(Value::Object(BTreeMap::from([
            ("path".to_owned(), Value::Text(relative)),
            ("sha256".to_owned(), Value::Text(digest)),
            ("document_path".to_owned(), Value::Text(document_relative)),
            ("document_sha256".to_owned(), Value::Text(document_digest)),
            ("approval".to_owned(), Value::Text("unapproved".to_owned())),
        ])))
    }

    fn prepare_release(
        &mut self,
        step: usize,
        fields: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let requests = artifact_requests(fields).map_err(|error| Failure::profile(step, &error))?;
        let checks: Vec<_> = requests
            .iter()
            .map(|request| self.check_profile_release(step, request))
            .collect::<Result<_, _>>()?;
        let manifest = self.release_manifest_for(step, &checks)?;
        let drawing = self.pattern.as_ref().ok_or_else(|| {
            Failure::at(step, "prepare_release", "package preparation needs a draft")
        })?;
        for (index, checked) in checks.iter().enumerate() {
            check_candidate(
                drawing,
                checked,
                &manifest,
                (checks.len() > 1).then_some(index),
            )
            .map_err(|error| Failure::profile(step, &error))?;
        }
        let mut members = BTreeMap::new();
        for (request, checked) in requests.into_iter().zip(checks) {
            let replayed = self.check_profile_release(step, request)?;
            retain_verified_members(&mut members, checked, &replayed)
                .map_err(|error| Failure::profile(step, &error))?;
        }
        stage_candidate(&mut self.base, members, manifest)
            .map_err(|error| Failure::profile(step, &error))
    }

    fn prepare_profile_pdf(
        step: usize,
        request: FactoryDraftRequest<'_>,
        pattern: &sc_artifacts::Pattern,
        layout: sc_artifacts::PageLayout,
        stage: ArtifactStage,
        construction: sc_artifacts::PdfConstruction<'_>,
    ) -> Result<sc_artifacts::PdfArtifact, Failure> {
        if request.fields.contains_key("layers") {
            let (operation, message) = if stage == ArtifactStage::Production {
                (
                    "check_profile_release",
                    "a PDF production check uses the fields from its pinned profile",
                )
            } else {
                (
                    "profile_pdf_preview",
                    "a PDF preview uses the fields from its pinned profile",
                )
            };
            return Err(Failure::at(step, operation, message));
        }
        write_profile_pdf(
            &request.pin,
            &request.profile,
            pattern,
            layout,
            request.fields.get("notch_context"),
            stage,
            construction,
        )
        .map_err(|error| Failure::profile(step, &error))
    }

    fn prepare_profile_hpgl(
        &self,
        step: usize,
        request: FactoryDraftRequest<'_>,
        roll_width_um: i64,
        stage: ArtifactStage,
    ) -> Result<sc_artifacts::HpglArtifact, Failure> {
        let operation = if stage == ArtifactStage::Production {
            "check_profile_release"
        } else {
            "profile_hpgl_draft"
        };
        let fail = |message| Failure::at(step, operation, message);
        if request.fields.contains_key("layers") {
            return Err(fail(
                "plotter drafts currently use the saved factory pen map",
            ));
        }
        let flattening = sc_artifacts::Flattening {
            bound: 100,
            achieved: crate::draft::TOLERANCE + 1,
        };
        let description = self
            .document()
            .ok_or_else(|| fail("a profile plot needs a current drawing description"))?;
        let revision = self.revision_text();
        write_profile_hpgl(
            &request.pin,
            &request.profile,
            roll_width_um,
            flattening,
            ProfilePlotPolicy {
                notch_context: request.fields.get("notch_context"),
                stage,
                cut_labels: request.cut_labels,
            },
            |solution, shrinkage, contour| {
                self.check_profile_candidate(
                    step,
                    &description,
                    &revision,
                    &|piece, net, offset| {
                        contour.check_bends(solution, shrinkage, piece, net, offset)
                    },
                )
            },
        )
        .map_err(|error| Failure::profile(step, &error))
    }

    fn prepare_named_dxf(
        &self,
        step: usize,
        mut request: FactoryDraftRequest<'_>,
        stage: ArtifactStage,
    ) -> Result<sc_artifacts::DxfArtifact, Failure> {
        let composition = if let Some(layers) = request.fields.get("layers") {
            DxfProfileInputs::bind_named(&request.pin, &request.profile)
                .map_err(|error| Failure::profile(step, &error))?;
            let has_pieces = self
                .pattern
                .as_ref()
                .is_some_and(|pattern| !pattern.pieces.is_empty());
            compose_named_fields(&mut request.profile, layers, has_pieces)
                .map_err(|error| Failure::profile(step, &error))?
        } else {
            DraftComposition::default()
        };
        let binding = DxfProfileInputs::bind_named(&request.pin, &request.profile)
            .map_err(|error| Failure::profile(step, &error))?;
        self.write_profile_dxf_candidate(step, &request, &binding, &composition, stage)
    }

    fn write_profile_dxf_candidate(
        &self,
        step: usize,
        request: &FactoryDraftRequest<'_>,
        binding: &DxfProfileInputs<'_>,
        composition: &DraftComposition,
        stage: ArtifactStage,
    ) -> Result<sc_artifacts::DxfArtifact, Failure> {
        const MAX_CANDIDATES: usize = 16;
        let profile = &request.profile;
        let notch_context = request.fields.get("notch_context");
        let operation = if stage == ArtifactStage::Production {
            "check_profile_release"
        } else {
            "profile_dxf_draft"
        };
        let fail = |message: String| Failure::at(step, operation, message);
        let description = self.document().ok_or_else(|| {
            fail("a profile DXF draft needs a current drawing description".to_owned())
        })?;
        let current = self
            .pattern
            .as_ref()
            .ok_or_else(|| fail("a profile DXF export needs a draft first".to_owned()))?;
        let has_pieces = !current.pieces.is_empty();
        let shrinkage = if has_pieces {
            DraftShrinkage::bind(profile, stage).map_err(|error| Failure::profile(step, &error))?
        } else {
            DraftShrinkage::Undeclared
        };
        let revision = self.revision_text();
        let mut roots = vec![
            binding.units().name.as_str(),
            binding.version().name.as_str(),
            binding.cut_sew_swap().name.as_str(),
        ];
        let allowance = profile
            .parameters
            .iter()
            .find(|field| field.name == "seam_allowance_policy");
        if has_pieces && allowance.is_none_or(|field| field.state != sc_profiles::State::Unknown) {
            for field in ["max_cutting_width_mm", "min_knife_radius_mm"] {
                if profile
                    .parameters
                    .iter()
                    .any(|parameter| parameter.name == field)
                {
                    roots.push(field);
                }
            }
            if let Some(allowance) = allowance {
                roots.push(allowance.name.as_str());
            }
        }
        let flattening = sc_artifacts::Flattening {
            bound: 100,
            achieved: crate::draft::TOLERANCE + 1,
        };
        let mut artifact = None;
        let mut writer_failure = None;
        let outcome = profile
            .check_artifact_candidates(
                sc_artifacts::TARGET,
                &roots,
                Limits::default(),
                MAX_CANDIDATES,
                |solution| {
                    writer_failure = None;
                    let mut refuse = |error: Refusal| {
                        let rejection = GeometryRejection {
                            fields: vec![error.field.clone()],
                            message: error.message.clone(),
                        };
                        writer_failure = Some(error);
                        rejection
                    };
                    let plan = binding
                        .plan_draft(current, Some(solution), notch_context, stage)
                        .map_err(&mut refuse)?;
                    let contour = plan.contour();
                    let drawing = self.check_profile_candidate(
                        step,
                        &description,
                        &revision,
                        &|piece, net, offset| {
                            contour.check_bends(solution, &shrinkage, piece, net, offset)
                        },
                    )?;
                    let drawing = Self::annotate_dxf_cut_plan(drawing, request.cut_labels)?;
                    let written = binding
                        .write_draft(
                            &drawing,
                            flattening,
                            Some(solution),
                            &shrinkage,
                            composition,
                            plan,
                        )
                        .map_err(refuse)?;
                    artifact = Some(written);
                    Ok(())
                },
            )
            .map_err(|error| fail(error.to_string()))?;
        match outcome {
            CandidateOutcome::Accepted { .. } => {
                artifact.ok_or_else(|| fail("the checked candidate produced no drawing".to_owned()))
            }
            CandidateOutcome::Discrete(resolution) => {
                if let Outcome::Satisfied(solution) = &resolution.outcome {
                    let open = solution
                        .open_facts
                        .first()
                        .map(|fact| &fact.field)
                        .or_else(|| resolution.unresolved_unbounded_fields.first());
                    if let Some(open) = open {
                        return Err(Failure::at(
                            step,
                            "release_unknown_blocking",
                            format!("{open} needs a recorded human observation"),
                        )
                        .with_field(open));
                    }
                }
                Err(fail(resolution.explanations.join("\n")))
            }
            CandidateOutcome::Stopped {
                rejected, reason, ..
            } => {
                if let Some(error) = writer_failure {
                    return Err(Failure::profile(step, &error));
                }
                let message = rejected
                    .iter()
                    .map(|rejection| {
                        format!("{}: {}", rejection.fields.join(", "), rejection.message)
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                Err(fail(format!(
                    "candidate search stopped ({reason:?})\n{message}"
                )))
            }
        }
    }

    fn check_profile_candidate(
        &self,
        step: usize,
        description: &BTreeMap<String, Value>,
        revision: &str,
        check_knife: &crate::draft::KnifeCheck<'_>,
    ) -> Result<sc_artifacts::Pattern, GeometryRejection> {
        let lengths =
            self.lengths_for(step, Some(description))
                .map_err(|error| GeometryRejection {
                    fields: vec![],
                    message: error.message,
                })?;
        crate::draft::profile_draft(
            &lengths,
            description,
            &self.design_text,
            revision,
            check_knife,
        )
    }

    fn annotate_dxf_cut_plan(
        mut drawing: sc_artifacts::Pattern,
        cut_labels: Option<&BTreeMap<String, String>>,
    ) -> Result<sc_artifacts::Pattern, GeometryRejection> {
        const LABEL_GAP_UM: i64 = 12_000;
        let Some(labels) = cut_labels else {
            return Ok(drawing);
        };
        for piece in &mut drawing.pieces {
            let Some(label) = labels.get(&piece.name) else {
                continue;
            };
            let vertices = piece.cut.iter().chain(&piece.sew);
            let left = vertices
                .clone()
                .map(|at| at.x())
                .min()
                .unwrap_or(piece.grain.from.x());
            let y = vertices
                .map(|at| at.y())
                .max()
                .unwrap_or(piece.grain.from.y())
                .max(piece.grain.from.y())
                + LABEL_GAP_UM;
            let at = sc_geometry::Point::new(left, y).map_err(|error| GeometryRejection {
                fields: vec!["cut_instructions".to_owned()],
                message: format!(
                    "the cut label for {} is outside the drawing range: {error}",
                    piece.name
                ),
            })?;
            piece.labels = vec![sc_artifacts::Text {
                at,
                text: label.clone(),
            }];
        }
        Ok(drawing)
    }

    // Each point names two lengths, a recipe binding or an input, or `zero`.
    fn render(&mut self, step: usize, fields: &BTreeMap<String, Value>) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "render", message);
        let known = self.lengths(step)?;
        let listed = fields
            .get("outline")
            .and_then(Value::as_list)
            .ok_or_else(|| fail("render needs an outline".to_owned()))?;
        let mut points = Vec::new();
        for point in listed {
            let names = point.as_list().unwrap_or(&[]);
            let [x, y] = names else {
                return Err(fail("each outline point names two lengths".to_owned()));
            };
            let read = |name: &Value| -> Result<i64, Failure> {
                let name = name
                    .as_text()
                    .ok_or_else(|| fail("a point's lengths are named as text".to_owned()))?;
                known
                    .get(name)
                    .copied()
                    .ok_or_else(|| fail(format!("no length is named {name}")))
            };
            points.push((read(x)?, read(y)?));
        }
        let drawing = svg(&points).map_err(fail)?;
        self.drawing = Some(drawing.clone());
        Ok(Value::Text(drawing))
    }

    fn export(&mut self, step: usize, fields: &BTreeMap<String, Value>) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "export", message);
        let target = fields
            .get("path")
            .and_then(Value::as_text)
            .ok_or_else(|| fail("export needs a path".to_owned()))?;
        let path = output_path(target).map_err(fail)?;
        let drawing = self
            .drawing
            .clone()
            .ok_or_else(|| fail("export needs a render first".to_owned()))?;
        let digest = sc_store::sha256_hex(drawing.as_bytes());
        self.base
            .set_file(path, drawing)
            .map_err(|error| fail(error.to_string()))?;
        Ok(Value::Text(digest))
    }

    fn stage_profile(
        &mut self,
        step: usize,
        item: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "stage_profile", message);
        let refused = |errors: Vec<Refusal>| {
            errors.first().map_or_else(
                || fail("the profile could not be read".to_owned()),
                |error| Failure::profile(step, error),
            )
        };
        let contents = item
            .get("profile")
            .ok_or_else(|| fail("supply the Factory Profile to stage".to_owned()))?;
        let ledger = EvidenceLedger::load(&self.base).map_err(refused)?;
        let profile = Profile::read_with_ledger(contents, &ledger).map_err(refused)?;
        let (path, text) = self
            .profile_save_contents(&profile)
            .map_err(|mut failure| {
                failure.step = Some(step);
                failure
            })?;
        let result = Value::Text(path.to_string());
        if self.base.file(&path).is_none() {
            self.base
                .set_file(path, text)
                .map_err(|error| fail(error.to_string()))?;
        }
        Ok(result)
    }

    fn check_profile_observation(
        &self,
        ledger: &EvidenceLedger,
        observation: &Value,
    ) -> Result<EvidenceRecord, Failure> {
        let record = EvidenceRecord::read(observation).map_err(|refusals| {
            refusals.first().map_or_else(
                || Failure::inspection("invalid_input", "The observation could not be read."),
                Failure::from,
            )
        })?;
        let scope = record.scope();
        let profile = self.checked_profile_pin(
            scope.profile_id(),
            &scope.content_version().to_string(),
            ledger,
        )?;
        let field = scope.parameter();
        if !profile
            .parameters
            .iter()
            .any(|parameter| parameter.name == field)
        {
            return Err(Failure::inspection(
                "profile_evidence_parameter",
                format!("The saved profile has no field named {field}."),
            ));
        }
        if !scope.matches_receiver_and_target(&profile) {
            return Err(Failure::inspection(
                "profile_evidence_scope",
                "The observation must use a receiver version and artifact target accepted by the saved profile.",
            ));
        }
        Ok(record)
    }

    fn stage_profile_observation(
        &mut self,
        step: usize,
        item: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let observation = item
            .get("observation")
            .filter(|_| item.len() == 2)
            .ok_or_else(|| Failure::at(step, "invalid_input", "Give one evidence observation."))?;
        let refused = |errors: Vec<Refusal>| {
            errors.first().map_or_else(
                || {
                    Failure::at(
                        step,
                        "stage_profile_observation",
                        "The ledger could not be staged.",
                    )
                },
                |error| Failure::profile(step, error),
            )
        };
        let mut ledger = EvidenceLedger::load(&self.base).map_err(refused)?;
        let record = self
            .check_profile_observation(&ledger, observation)
            .map_err(|mut failure| {
                failure.step = Some(step);
                failure
            })?;
        ledger
            .append(record)
            .map_err(|error| Failure::profile(step, &error))?;
        ledger.stage(&mut self.base).map_err(refused)?;
        Ok(Value::Text(EVIDENCE_LEDGER_PATH.to_owned()))
    }

    fn stage_profile_withdrawal(
        &mut self,
        step: usize,
        item: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let input = item
            .get("revocation")
            .filter(|_| item.len() == 2)
            .ok_or_else(|| Failure::at(step, "invalid_input", "Give one evidence withdrawal."))?;
        let refused = |errors: Vec<Refusal>| {
            errors.first().map_or_else(
                || {
                    Failure::at(
                        step,
                        "stage_profile_withdrawal",
                        "The ledger could not be staged.",
                    )
                },
                |error| Failure::profile(step, error),
            )
        };
        let record = read_profile_withdrawal(input).map_err(|mut failure| {
            failure.step = Some(step);
            failure
        })?;
        let mut ledger = EvidenceLedger::load(&self.base).map_err(refused)?;
        ledger
            .revoke(record)
            .map_err(|error| Failure::profile(step, &error))?;
        ledger.stage(&mut self.base).map_err(refused)?;
        Ok(Value::Text(EVIDENCE_LEDGER_PATH.to_owned()))
    }

    fn checked_profile_edition(
        path: &FilePath,
        bytes: &[u8],
        ledger: &EvidenceLedger,
    ) -> Result<Profile, Failure> {
        let unreadable = || {
            Failure::inspection(
                "profile_edition_unreadable",
                "The private edition could not be read.",
            )
        };
        let text = std::str::from_utf8(bytes).map_err(|_| unreadable())?;
        let value = sc_store::parse(text).map_err(|_| unreadable())?;
        let profile = Profile::read_with_ledger(&value, ledger)
            .map_err(|refusals| refusals.first().map_or_else(unreadable, Failure::from))?;
        let canonical_path =
            Profile::edition_path(&profile.profile_id, &profile.content_version.to_string());
        if canonical_path.as_ref() != Some(path) {
            return Err(Failure::inspection(
                "profile_edition_identity",
                "The profile identity and edition do not match its project path.",
            ));
        }
        Ok(profile)
    }

    fn checked_profile_pin(
        &self,
        profile_id: &str,
        edition: &str,
        ledger: &EvidenceLedger,
    ) -> Result<Profile, Failure> {
        let path = Profile::edition_path(profile_id, edition).ok_or_else(|| {
            Failure::inspection(
                "profile_edition_pin",
                "Give a profile name and exact content version.",
            )
        })?;
        let bytes = self.base.file(&path).ok_or_else(|| {
            Failure::inspection(
                "profile_edition_missing",
                "The open project has no profile at that edition.",
            )
        })?;
        Self::checked_profile_edition(&path, bytes, ledger)
    }

    fn profile_save_contents(&self, profile: &Profile) -> Result<(FilePath, String), Failure> {
        let fail = |message: String| Failure::inspection("stage_profile", message);
        let refused = |errors: Vec<Refusal>| {
            errors.first().map_or_else(
                || fail("the profile could not be read".to_owned()),
                Failure::from,
            )
        };
        let prefix = format!("profiles/{}/", profile.profile_id);
        let path = FilePath::new(&format!("{prefix}{}.json", profile.content_version))
            .map_err(|error| fail(error.to_string()))?;
        let text = profile.to_value().to_text();
        if let Some(bytes) = self.base.file(&path) {
            if bytes != text.as_bytes() {
                return Err(Failure::inspection(
                    "profile_change_without_version",
                    "content_version: this version already holds different content",
                ));
            }
            return Ok((path, text));
        }

        let mut latest: Option<Profile> = None;
        for (stored_path, bytes) in self.base.files() {
            let Some(name) = stored_path.as_str().strip_prefix(&prefix) else {
                continue;
            };
            if !name.ends_with(".json") || name.contains('/') {
                continue;
            }
            let unreadable = || fail("a saved profile edition could not be read".to_owned());
            let stored = std::str::from_utf8(bytes).map_err(|_| unreadable())?;
            let stored = sc_store::parse(stored).map_err(|_| unreadable())?;
            let edition = Profile::from_value(&stored).map_err(refused)?;
            if name != format!("{}.json", edition.content_version)
                || edition.profile_id != profile.profile_id
            {
                return Err(fail(
                    "the saved profile edition does not match its stored identity".to_owned(),
                ));
            }
            if latest
                .as_ref()
                .is_none_or(|old| old.content_version < edition.content_version)
            {
                latest = Some(edition);
            }
        }
        if let Some(previous) = latest {
            check_succession(&previous, profile).map_err(|error| Failure::from(&error))?;
        }
        Ok((path, text))
    }

    fn read_profile_share(
        &mut self,
        step: usize,
        item: &BTreeMap<String, Value>,
        allowed_extra: &[&str],
    ) -> Result<ProfileSharePreview, Failure> {
        let invalid = || {
            Failure::at(
                step,
                "profile_share_pin_invalid",
                "give a saved profile identity and exact content version",
            )
        };
        if item.keys().any(|name| {
            !matches!(name.as_str(), "do" | "profile_id" | "content_version")
                && !allowed_extra.contains(&name.as_str())
        }) {
            return Err(invalid());
        }
        let text = |name| item.get(name).and_then(Value::as_text).ok_or_else(invalid);
        preview_profile_share(
            &mut self.store,
            text("profile_id")?,
            text("content_version")?,
        )
        .map_err(|error| Failure::profile(step, &error))
    }

    fn prepare_profile_share(
        &mut self,
        step: usize,
        item: &BTreeMap<String, Value>,
    ) -> Result<Value, Failure> {
        let unconfirmed = || {
            Failure::at(
                step,
                "profile_share_digest_mismatch",
                "confirm the SHA-256 shown in the public preview for this edition",
            )
        };
        let expected = item
            .get("sha256")
            .and_then(Value::as_text)
            .ok_or_else(unconfirmed)?;
        let preview = self.read_profile_share(step, item, &["sha256"])?;
        if preview.digest() != expected {
            return Err(unconfirmed());
        }
        let unavailable = || {
            Failure::at(
                step,
                "profile_share_packet_unavailable",
                "the review packet could not be staged",
            )
        };
        let path = FilePath::new(&format!("profile-review/{}.json", preview.digest()))
            .map_err(|_| unavailable())?;
        let result = Value::Text(path.to_string());
        let bytes = preview.canonical_payload().into_bytes();
        match self.base.file(&path) {
            Some(existing) if existing == bytes => {}
            Some(_) => return Err(unavailable()),
            None => self.base.set_file(path, bytes).map_err(|_| unavailable())?,
        }
        Ok(result)
    }

    fn save(&mut self, step: usize) -> Result<Value, Failure> {
        let project = self
            .project()
            .map_err(|message| Failure::at(step, "save", message))?;
        let commit = self
            .store
            .save_if_current(&project, self.saved_digest.as_deref())
            .map_err(|error| {
                let code = if error == ProjectError::StaleSave {
                    "stale_project"
                } else {
                    "save"
                };
                Failure::at(step, code, error.to_string())
            })?;
        self.saved_digest = Some(project.digest());
        self.base = project;
        Ok(Value::Text(format!("{commit:?}").to_lowercase()))
    }

    // What a project holds today: the inputs and the recipe, the Design's authored content so far.
    fn project(&self) -> Result<Project, String> {
        let mut project = self.base.clone();
        project.set_field("design", Value::Text(self.design_text.clone()));
        project.set_field("revision", Value::Text(self.revision_text()));
        // Saved separately from the revision: undo can move the Design below the highest one issued.
        let maximum = self
            .bus
            .maximum_issued_revision()
            .ok_or("this bus has no journal")?;
        project.set_field("maximum_issued_revision", Value::Text(maximum.to_string()));
        let sequence = self.bus.audit_sequence().ok_or("this bus has no journal")?;
        project.set_field(
            "audit_sequence",
            Value::Text(sequence.as_revision().to_string()),
        );
        project.set_field("identities_issued", Value::Text(self.next_id.to_string()));
        let path = |text: &str| sc_store::FilePath::new(text).map_err(|error| error.to_string());
        project
            .set_file(path("inputs.json")?, self.measurement_records().to_text())
            .map_err(|error| error.to_string())?;
        project
            .set_file(path("recipe.formula")?, self.recipe.clone())
            .map_err(|error| error.to_string())?;
        let drafting = &self.bus.state().definition().drafting;
        if !drafting.is_empty() {
            let text = match self.current_draft() {
                Some((document, true)) => Value::Object(document).to_text(),
                _ => drafting.clone(),
            };
            project
                .set_file(path("draft.json")?, text)
                .map_err(|error| error.to_string())?;
        }
        Ok(project)
    }

    fn measurement_records(&self) -> Value {
        Value::List(
            self.inputs
                .iter()
                .map(|input| {
                    Value::Object(BTreeMap::from([
                        ("token".to_owned(), Value::Text(input.token.clone())),
                        ("um".to_owned(), Value::Int(input.value.as_micrometres())),
                    ]))
                })
                .collect(),
        )
    }

    fn reopen(&mut self, step: usize) -> Result<Value, Failure> {
        let fail = |message: String| Failure::at(step, "reopen", message);
        let saved = self.store.load().map_err(|error| fail(error.to_string()))?;
        if project_design(&saved.project) != Some(self.design) {
            return Err(fail(
                "the saved project belongs to a different design".to_owned(),
            ));
        }
        let path = |text: &str| sc_store::FilePath::new(text).map_err(|error| error.to_string());
        let inputs = saved
            .project
            .file(&path("inputs.json").map_err(fail)?)
            .ok_or_else(|| fail("the project has no inputs.json".to_owned()))?;
        let text = String::from_utf8_lossy(inputs).into_owned();
        let parsed = sc_store::parse(&text).map_err(|error| fail(error.to_string()))?;
        let mut holder = BTreeMap::new();
        holder.insert("inputs".to_owned(), parsed);
        let inputs = read_inputs(&holder).map_err(|failure| fail(failure.message))?;
        let recipe = saved
            .project
            .file(&path("recipe.formula").map_err(fail)?)
            .ok_or_else(|| fail("the project has no recipe.formula".to_owned()))?;
        let recipe = String::from_utf8_lossy(recipe).into_owned();
        // A project saved before anything was drafted has no description, and a draft then says so.
        let drafting = Self::saved_document(&saved.project).map_err(fail)?;
        let counter = |name| project_counter(&saved.project, name);
        let revision = DesignRevision::from_counter(counter("revision").map_err(fail)?);
        let maximum =
            DesignRevision::from_counter(counter("maximum_issued_revision").map_err(fail)?);
        let sequence = DesignRevision::from_counter(counter("audit_sequence").map_err(fail)?);
        let next_id = counter("identities_issued").map_err(fail)?;
        if let Some(draft) = &drafting {
            crate::draft::validate_draft_ids(&draft.document, self.design, next_id)
                .map_err(fail)?;
        }
        // Undo does not cross a reopen yet, but revisions and audit numbers carry on and are never reissued.
        let text = drafting.as_ref().map_or("", |draft| draft.text.as_str());
        let pieces = drafting
            .as_ref()
            .and_then(|draft| crate::draft::authored_draft_pieces(&draft.document).ok());
        let garment = build(self.design, revision, &inputs, &recipe, text, pieces).map_err(fail)?;
        let model = drafting.as_ref().and_then(|draft| {
            let solved = self
                .solved_with_recipe(step, &inputs, Some(&draft.document), &recipe)
                .ok()?;
            let evaluated = self.tried(step, &solved, &recipe).ok()?;
            let drawing = crate::draft::drawing(
                &known_lengths(&solved, &evaluated),
                &draft.document,
                &self.design_text,
                &garment.inputs().revision().to_string(),
                None,
            )
            .ok()?;
            drawing
                .model(&draft.document, &garment, garment.inputs().inputs())
                .ok()
        });
        let garment = match model {
            Some(model) => restore_draft_model(garment, model).map_err(fail)?,
            None => garment,
        };
        let mut bus = new_bus(
            garment,
            self.design,
            self.actor,
            self.identities,
            &self.authorities,
            vec![],
        )
        .map_err(fail)?;
        bus.resume_issuance(maximum, CommandAuditSequence::from_revision(sequence))
            .map_err(|error| fail(error.to_string()))?;

        self.bus = bus;
        self.inputs = inputs;
        self.recipe = recipe;
        self.next_id = self.next_id.max(next_id);
        self.pattern = None;
        self.undo.clear();
        self.redo.clear();
        self.saved_digest = Some(saved.project.digest());
        self.base = saved.project;
        Ok(Value::Text(self.revision_text()))
    }
}

fn has_draft_model(garment: &DesignGarment<DesignSources>) -> bool {
    garment.draft_material_count() != 0
        || !garment.inputs().structure().pieces().pieces().is_empty()
}

fn history_record(history: CommandHistoryChange) -> Value {
    let group_id = |group: CommandGroupId| Value::Text(group.entity_id().to_string());
    Value::Object(BTreeMap::from([
        (
            "dropped_undo".to_owned(),
            history.dropped_undo().map_or(Value::Null, group_id),
        ),
        (
            "discarded_redo".to_owned(),
            Value::List(
                history
                    .discarded_redo()
                    .iter()
                    .copied()
                    .map(group_id)
                    .collect(),
            ),
        ),
    ]))
}

fn revision_change_record(change: &CommandRevisionChange) -> Value {
    let direction = match change.direction {
        None => Value::Null,
        Some(CommandHistoryDirection::Undo) => Value::Text("undo".to_owned()),
        Some(CommandHistoryDirection::Redo) => Value::Text("redo".to_owned()),
    };
    Value::Object(BTreeMap::from([
        (
            "audit_sequence".to_owned(),
            Value::Text(change.sequence.as_revision().to_string()),
        ),
        (
            "group_id".to_owned(),
            Value::Text(change.group.entity_id().to_string()),
        ),
        (
            "revision".to_owned(),
            Value::Text(change.revision.to_string()),
        ),
        ("direction".to_owned(), direction),
        (
            "commands".to_owned(),
            Value::List(
                change
                    .commands
                    .iter()
                    .map(|command| Value::Text(command.token().to_owned()))
                    .collect(),
            ),
        ),
    ]))
}

fn draft_model_change(
    text: String,
    pieces: Vec<AuthoredDraftPiece>,
    model: DraftModel,
) -> ChangeDrafting {
    ChangeDrafting::with_materials(
        text,
        pieces,
        model.inputs.structure().clone(),
        model.inputs.materials().clone(),
        model.material_count,
    )
}

fn restore_draft_model(
    garment: DesignGarment<DesignSources>,
    model: DraftModel,
) -> Result<DesignGarment<DesignSources>, String> {
    let rows = garment
        .authored_draft_pieces()
        .ok_or("a draft model needs authored pieces")?;
    let mut definition = garment.definition().clone();
    let mut sewing = definition.sewing.definition().clone();
    sewing.inputs = model.inputs;
    definition.sewing = DesignSewing::new(sewing).map_err(|error| error.to_string())?;
    let garment =
        DesignGarment::with_authored_draft_model(definition, rows.to_vec(), model.material_count)
            .map_err(|error| error.to_string())?;
    garment
        .validate_current()
        .map_err(|error| error.to_string())?;
    Ok(garment)
}

fn project_design(project: &Project) -> Option<EntityId> {
    project.field("design")?.as_text()?.parse().ok()
}

fn project_counter(project: &Project, name: &str) -> Result<u128, String> {
    project
        .field(name)
        .and_then(Value::as_text)
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| format!("the project has no whole number {name}"))
}

// A size, and every length a session can name there.
type SizedLengths = (String, BTreeMap<String, i64>);

fn output_path(name: &str) -> Result<FilePath, String> {
    let path = FilePath::new(name).map_err(|error| error.to_string())?;
    if candidate_path(&path) {
        return Err(
            "the release-candidates directory belongs to immutable release packages".to_owned(),
        );
    }
    Ok(path)
}

fn pdf_layout(fields: &BTreeMap<String, Value>) -> Option<sc_artifacts::PageLayout> {
    use sc_artifacts::{PageLayout, Sheet};
    let sheet = match fields.get("layout").and_then(Value::as_text)? {
        "a0" => return Some(PageLayout::Single(Sheet::A0)),
        "a0_tiled" => Sheet::A0,
        "a3_tiled" => Sheet::A3,
        "a4_tiled" => Sheet::A4,
        _ => return None,
    };
    Some(PageLayout::Tiled {
        sheet,
        overlap: 10_000,
    })
}

// The recipe with its asserts taken out. A statement ends where the next one starts.
fn without_asserts(recipe: &str) -> String {
    let mut out = String::with_capacity(recipe.len());
    let mut skipping = false;
    for line in recipe.lines() {
        let start = line.trim_start();
        if start.starts_with("assert ") {
            skipping = true;
        } else if start.starts_with("let ") {
            skipping = false;
        }
        if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn known_lengths(inputs: &[Input], evaluated: &Value) -> BTreeMap<String, i64> {
    let mut known: BTreeMap<String, i64> = inputs
        .iter()
        .map(|input| (input.token.clone(), input.value.as_micrometres()))
        .collect();
    known.insert("zero".to_owned(), 0);
    if let Value::List(bindings) = evaluated {
        for binding in bindings {
            let Some(binding) = binding.as_object() else {
                continue;
            };
            let (Some(name), Some(kind), Some(value)) = (
                binding.get("name").and_then(Value::as_text),
                binding.get("kind").and_then(Value::as_text),
                binding.get("value").and_then(Value::as_text),
            ) else {
                continue;
            };
            if let ("length", Ok(number)) = (kind, value.parse::<i64>()) {
                known.insert(name.to_owned(), number);
            }
        }
    }
    known
}

// Runs the recipe against one Design's inputs, whichever Design that is.
fn evaluate_design(root: &DesignInputs<DesignSources>, step: usize) -> Result<Value, Failure> {
    let fail = |code, error: String| Failure::at(step, code, error);
    let scope = root
        .prepare_formula_scope(limits())
        .map_err(|error| fail("recipe", error.to_string()))?;
    let normalized = scope
        .normalize_recipe()
        .map_err(|error| fail("recipe", error.to_string()))?;
    let checked = normalized
        .check_kinds()
        .map_err(|error| fail("recipe", error.to_string()))?;
    let proof = checked.proof();
    let statements = proof.statements().len();
    let dependencies = proof.dependencies().count();
    let nodes: usize = proof
        .statements()
        .iter()
        .map(|statement| match statement.kind() {
            FormulaCheckedStatementKind::Let { expression } => expression.node_count(),
            FormulaCheckedStatementKind::Assert { left, right } => {
                left.node_count() + right.node_count()
            }
        })
        .sum();
    let plan = proof
        .admit_execution(FormulaRecipeExecutionLimits::new(
            statements,
            nodes,
            2 * nodes + dependencies,
            statements,
        ))
        .map_err(|error| fail("recipe", error.to_string()))?
        .prepare_scalar(root.inputs())
        .map_err(|error| fail("recipe", error.to_string()))?;
    let context = FormulaScalarExecutionContext::new(
        FormulaToleranceContext::empty(),
        FormulaSizeContext::empty(),
    );
    let result = plan
        .replay(context)
        .map_err(|error| fail("recipe", error.to_string()))?;
    let canonical = result
        .canonical_bindings(1 << 20)
        .map_err(|error| fail("recipe", error.to_string()))?;
    Ok(Value::List(bindings(canonical.as_str())))
}

fn limits() -> DesignResourceLimits {
    DesignResourceLimits::new(NonZeroUsize::MAX, NonZeroUsize::MAX, NonZeroU64::MAX)
}

fn new_bus(
    garment: sc_core::design::DesignGarment<DesignSources>,
    design: EntityId,
    actor: CommandActorClaim,
    identities: Identities,
    authorities: &[CommandAuthority],
    reserve: Vec<EntityId>,
) -> Result<CommandBus<DesignSources, LocalOperator>, String> {
    let scope = CommandScope::new(
        design,
        CommandId::ALL.to_vec(),
        SystemTime::UNIX_EPOCH,
        SystemTime::UNIX_EPOCH + Duration::from_secs(2),
    )
    .map_err(|error| error.to_string())?;
    let grant = CommandGrant::new(
        identities.nth(20),
        actor,
        authorities.to_vec(),
        scope,
        CommandGrantStatus::Active,
    )
    .map_err(|error| error.to_string())?;
    let capacity = |value: usize| NonZeroUsize::new(value).unwrap_or(NonZeroUsize::MIN);
    let mut bus = CommandBus::with_edit_history(
        garment,
        LocalOperator {
            actor,
            grants: vec![grant],
        },
        reserve,
        capacity(MAX_ACTIONS),
        capacity(UNDO_DEPTH),
        capacity(MAX_ACTIONS),
    )
    .map_err(|error| error.to_string())?;
    let any = NonZeroUsize::MAX;
    bus.install_operation_limits(CommandOperationLimits::new(any, any, any, any))
        .map_err(|error| error.to_string())?;
    bus.install_model_limits(limits())
        .map_err(|error| error.to_string())?;
    bus.install_retained_limits(limits())
        .map_err(|error| error.to_string())?;
    Ok(bus)
}

// `(bindings (bind name kind:value (sources ...))...)` as a list of records.
fn bindings(canonical: &str) -> Vec<Value> {
    canonical
        .split("(bind ")
        .skip(1)
        .filter_map(|part| {
            let mut words = part.split_whitespace();
            let (name, typed) = (words.next()?, words.next()?);
            let (kind, value) = typed.split_once(':')?;
            let mut fields = BTreeMap::new();
            fields.insert("name".to_owned(), Value::Text(name.to_owned()));
            fields.insert("kind".to_owned(), Value::Text(kind.to_owned()));
            fields.insert("value".to_owned(), Value::Text(value.to_owned()));
            Some(Value::Object(fields))
        })
        .collect()
}

// The one constraint the session's profile states: a value of a chosen input must be one of some allowed values.
fn solve(
    step: usize,
    inputs: &[Input],
    fields: &BTreeMap<String, Value>,
) -> Result<Value, Failure> {
    let fail = |message: String| Failure::at(step, "solve", message);
    let token = field(fields, "token")
        .map_err(|failure| fail(failure.message))?
        .as_text()
        .ok_or_else(|| fail("token must be text".to_owned()))?;
    let at_most = field(fields, "at_most_um")
        .map_err(|failure| fail(failure.message))?
        .as_int()
        .ok_or_else(|| fail("at_most_um must be a whole number".to_owned()))?;
    let input = inputs
        .iter()
        .find(|input| input.token == token)
        .ok_or_else(|| Failure::at(step, "unknown_input", format!("no input is named {token}")))?;
    let current = sc_constraints::Rational::int(input.value.as_micrometres());
    let limit = sc_constraints::Rational::int(at_most);
    let domain = Domain::Numbers {
        values: vec![current],
        unit: Some("um".to_owned()),
    };
    let variable = Variable::new(token, token, domain, Binding::Known(Fact::Number(current)));
    let rule = Rule::hard(
        "input-limit",
        vec![
            TemplatePart::Label(token.to_owned()),
            TemplatePart::Text(format!(" must be at most {at_most} micrometres")),
        ],
        Expr::Compare(
            sc_constraints::Comparison::AtMost,
            sc_constraints::Linear::var(token),
            sc_constraints::Linear::constant(limit, Some("um")),
        ),
    );
    let problem = Problem::new(AST_VERSION, vec![variable], vec![rule])
        .map_err(|error| fail(error.to_string()))?;
    let outcome = problem.solve(Limits::default());
    let verdict = solve_outcome_token(&outcome);
    let sentences = problem
        .explain(&outcome, &Catalog::english())
        .into_iter()
        .map(Value::Text)
        .collect();
    let mut record = BTreeMap::new();
    record.insert("outcome".to_owned(), Value::Text(verdict.to_owned()));
    record.insert("explanation".to_owned(), Value::List(sentences));
    Ok(Value::Object(record))
}

fn solve_outcome_token(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Satisfied(_) => "satisfied",
        Outcome::ProvenUnsatisfiable(_) => "proven_unsatisfiable",
        Outcome::Unknown { .. } => "unknown",
        Outcome::NumericallyFailed { .. } => "numerically_failed",
    }
}

fn profile_constraint_checks(profile: &Profile) -> Value {
    let targets: Vec<_> = if profile.accepts.is_empty() {
        vec![None]
    } else {
        profile
            .accepts
            .iter()
            .map(|target| Some(target.as_str()))
            .collect()
    };
    let checks = targets
        .into_iter()
        .map(|target| {
            let (outcome, explanations) = match profile.solve_constraints(target, Limits::default())
            {
                Ok(result) => (solve_outcome_token(&result.outcome), result.explanations),
                Err(error) => ("unavailable", vec![error.to_string()]),
            };
            Value::Object(BTreeMap::from([
                (
                    "target".to_owned(),
                    target.map_or(Value::Null, |target| Value::Text(target.to_owned())),
                ),
                ("outcome".to_owned(), Value::Text(outcome.to_owned())),
                (
                    "explanation".to_owned(),
                    Value::List(explanations.into_iter().map(Value::Text).collect()),
                ),
            ]))
        })
        .collect();
    Value::List(checks)
}

fn profile_edit_refusal(errors: Vec<Refusal>) -> Failure {
    errors.first().map_or_else(
        || {
            Failure::inspection(
                "profile_parameter",
                "The proposed Factory Profile edition could not be read.",
            )
        },
        Failure::from,
    )
}

fn read_profile_withdrawal(input: &Value) -> Result<RevocationRecord, Failure> {
    RevocationRecord::read(input).map_err(|refusals| {
        refusals.first().map_or_else(
            || Failure::inspection("invalid_input", "The withdrawal could not be read."),
            Failure::from,
        )
    })
}

/// The steps a session can take. Anything else is refused by name.
pub const STEPS: [&str; 34] = [
    "evaluate",
    "preview",
    "closures",
    "walk",
    "plant_balance_notch",
    "true_seam",
    "edit_edge",
    "references",
    "repair_reference",
    "regenerate",
    "grade",
    "check_extremes",
    "export_graded",
    "change",
    "undo",
    "redo",
    "solve",
    "render",
    "draft",
    "inspect_draft_pieces",
    "export_pattern",
    "check_profile_release",
    "preview_release_manifest",
    "preview_quote_pack",
    "export_quote_pack",
    "prepare_release",
    "export",
    "stage_profile",
    "stage_profile_observation",
    "stage_profile_withdrawal",
    "preview_profile_share",
    "prepare_profile_share",
    "save",
    "reopen",
];

/// Who is driving a session, and what they may do. `replay` is a local human holding what a recorded session needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    /// Whether this is an agent acting for its human principal, which the bus records on every command.
    pub agent: bool,
    /// What this caller may do. An agent can never hold `Approve`: the core refuses to build that grant.
    pub authorities: Vec<CommandAuthority>,
}

impl Caller {
    /// A local human, as the command line runs: everything a session's steps can need.
    #[must_use]
    pub fn local_human() -> Self {
        Self {
            agent: false,
            authorities: vec![
                CommandAuthority::Inspect,
                CommandAuthority::Propose,
                CommandAuthority::Commit,
                CommandAuthority::Generate,
            ],
        }
    }
}

fn object_of(value: &mut Value) -> Option<&mut BTreeMap<String, Value>> {
    match value {
        Value::Object(fields) => Some(fields),
        _ => None,
    }
}

fn piece_in<'a>(
    document: &'a mut BTreeMap<String, Value>,
    name: &str,
) -> Option<&'a mut BTreeMap<String, Value>> {
    let Some(Value::List(pieces)) = document.get_mut("pieces") else {
        return None;
    };
    pieces
        .iter_mut()
        .filter_map(object_of)
        .find(|piece| piece.get("name").and_then(Value::as_text) == Some(name))
}

// A choice at a split keeps what the reference holds. Anything else replaces it with what the caller stated.
fn repoint(held: &mut BTreeMap<String, Value>, fields: &BTreeMap<String, Value>) {
    if let Some(choose) = fields.get("choose") {
        held.insert("choose".to_owned(), choose.clone());
        return;
    }
    held.remove("choose");
    for name in ["at", "along", "before_end"] {
        held.remove(name);
    }
    for name in ["edge", "at", "along", "before_end"] {
        if let Some(value) = fields.get(name) {
            held.insert(name.to_owned(), value.clone());
        }
    }
}

// What each step needs. `change`, `undo` and `redo` are also refused by the bus itself, whose grant is built from the same list.
fn required(step: &str) -> Option<CommandAuthority> {
    match step {
        // Loading writes nothing. It discards unsaved work, and only a caller who may commit can have made any.
        "evaluate"
        | "solve"
        | "reopen"
        | "closures"
        | "walk"
        | "references"
        | "inspect_draft_pieces"
        | "preview_quote_pack"
        | "preview_profile_share" => Some(CommandAuthority::Inspect),
        "preview" => Some(CommandAuthority::Propose),
        "save"
        | "stage_profile"
        | "stage_profile_observation"
        | "stage_profile_withdrawal"
        | "prepare_profile_share" => Some(CommandAuthority::Commit),
        "draft"
        | "export_pattern"
        | "render"
        | "export"
        | "regenerate"
        | "grade"
        | "check_extremes"
        | "check_profile_release"
        | "preview_release_manifest"
        | "export_quote_pack"
        | "prepare_release" => Some(CommandAuthority::Generate),
        _ => None,
    }
}

/// A session opened to be driven one step at a time, which is what `replay` does with a file's steps. A front end
/// drives this and nothing else, so it has no way to change a Design that a session file does not also have.
pub struct Running<R: Repository> {
    state: Session<R>,
    next: usize,
}

/// Candidate diagnostics and the drawing accepted by the profile geometry checks, if any.
#[derive(Debug)]
pub struct PreparedProfileDraft {
    outcome: CandidateOutcome,
    drawing: Option<sc_artifacts::Pattern>,
}

impl PreparedProfileDraft {
    /// The discrete and geometry outcomes, including the reasons for any earlier rejections.
    #[must_use]
    pub const fn outcome(&self) -> &CandidateOutcome {
        &self.outcome
    }

    /// Takes the checked drawing so it can be used by release preparation.
    #[must_use]
    pub fn into_drawing(self) -> Option<sc_artifacts::Pattern> {
        self.drawing
    }
}

impl<R: Repository> fmt::Debug for Running<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Running")
            .field("next", &self.next)
            .finish_non_exhaustive()
    }
}

impl<R: Repository> Running<R> {
    /// Opens a session against a project, reading its format, design, inputs and recipe. Its steps are the caller's.
    ///
    /// # Errors
    /// The session is malformed, or the project cannot be read.
    pub fn open(session: &Value, repository: R) -> Result<Self, Failure> {
        Self::open_as(session, repository, &Caller::local_human())
    }

    /// Opens a session for this caller, whose authority every later step is held to.
    ///
    /// # Errors
    /// The session is malformed, the project cannot be read, or the caller asks for what it cannot hold.
    pub fn open_as(session: &Value, repository: R, caller: &Caller) -> Result<Self, Failure> {
        let fields = session
            .as_object()
            .ok_or_else(|| Failure::session("a session must be an object"))?;
        if field(fields, "format")?.as_int() != Some(FORMAT) {
            return Err(Failure::session(format!(
                "this version reads session format {FORMAT}"
            )));
        }
        let design_text = field(fields, "design")?
            .as_text()
            .ok_or_else(|| Failure::session("design must be text"))?;
        let design: EntityId = design_text
            .parse()
            .map_err(|error| Failure::session(format!("design: {error}")))?;
        let inputs = read_inputs(fields)?;
        let recipe = field(fields, "recipe")?
            .as_text()
            .ok_or_else(|| Failure::session("recipe must be text"))?
            .to_owned();
        let identities = Identities::new(design);
        let actor = if caller.agent {
            CommandActorClaim::Agent {
                identity: identities.nth(22),
                principal: identities.nth(21),
            }
        } else {
            CommandActorClaim::Human(identities.nth(21))
        };
        let garment = build(
            design,
            DesignRevision::initial(),
            &inputs,
            &recipe,
            "",
            None,
        )
        .map_err(Failure::session)?;
        let bus = new_bus(
            garment,
            design,
            actor,
            identities,
            &caller.authorities,
            vec![],
        )
        .map_err(Failure::session)?;
        let (mut store, _) =
            ProjectStore::open(repository).map_err(|error| Failure::session(error.to_string()))?;
        // A project already here keeps whatever this session does not author.
        let (base, saved_digest) = match store.load() {
            Ok(loaded) => {
                let digest = loaded.project.digest();
                (loaded.project, Some(digest))
            }
            Err(ProjectError::NoProject) => (Project::new(), None),
            Err(error) => return Err(Failure::session(error.to_string())),
        };
        let next_id = if project_design(&base) == Some(design) {
            project_counter(&base, "identities_issued")
                .unwrap_or(DYNAMIC_ID_BASE)
                .max(DYNAMIC_ID_BASE)
        } else {
            DYNAMIC_ID_BASE
        };
        let state = Session {
            identities,
            design,
            actor,
            bus,
            inputs,
            undo: VecDeque::new(),
            redo: Vec::new(),
            history_change: None,
            next_id,
            store,
            base,
            saved_digest,
            design_text: design_text.to_owned(),
            recipe,
            drawing: None,
            pattern: None,
            fits_solved: RefCell::new(BTreeMap::new()),
            authorities: caller.authorities.clone(),
            trace: Vec::new(),
        };
        Ok(Self { state, next: 0 })
    }

    /// Copies the current project, including changes awaiting a save, without writing to its store.
    ///
    /// # Errors
    /// The live design cannot be represented as a project.
    pub fn project_snapshot(&self) -> Result<Project, Failure> {
        self.state
            .project()
            .map_err(|message| Failure::inspection("project_snapshot", message))
    }

    /// Takes one step, returning its transcript record. A step that failed changed nothing.
    ///
    /// # Errors
    /// The step failed, with a structured diagnostic.
    pub fn step(&mut self, item: &Value) -> Result<Value, Failure> {
        let step = self.next;
        let state = &mut self.state;
        state.history_change = None;
        let verb = item
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text)
            .unwrap_or("");
        if let Some(needed) = required(verb) {
            if !state.authorities.contains(&needed) {
                return Err(Failure::at(
                    step,
                    "unauthorized",
                    format!("{verb} needs the {} authority", needed.token()),
                ));
            }
        }
        let item = item
            .as_object()
            .ok_or_else(|| Failure::at(step, "session", "a step must be an object"))?;
        let what = item
            .get("do")
            .and_then(Value::as_text)
            .ok_or_else(|| Failure::at(step, "session", "a step needs a do field"))?;
        let result = match what {
            "evaluate" => state.evaluate(step)?,
            "preview" => state.preview(step, item)?,
            "closures" => state.closures(step)?,
            "walk" => state.walk(step)?,
            "plant_balance_notch" => state.plant_balance_notch(step, item)?,
            "true_seam" => state.true_seam(step, item)?,
            "edit_edge" => state.edit_edge(step, item)?,
            "references" => state.references(step)?,
            "regenerate" => state.regenerate(step, item)?,
            "grade" => state.grade(step, item)?,
            "check_extremes" => state.check_extremes(step)?,
            "export_graded" => state.export_graded(step, item)?,
            "repair_reference" => state.repair_reference(step, item)?,
            "change" => {
                let token = item
                    .get("token")
                    .and_then(Value::as_text)
                    .ok_or_else(|| Failure::at(step, "session", "change needs a token"))?;
                let value = item
                    .get("um")
                    .and_then(Value::as_int)
                    .ok_or_else(|| Failure::at(step, "session", "change needs um"))?;
                let value = Length::from_micrometres(value)
                    .map_err(|error| Failure::at(step, "invalid_value", error.to_string()))?;
                // A script may state the revision it edited, and the bus then checks that.
                let expected = match item.get("expect_revision").and_then(Value::as_text) {
                    None => None,
                    Some(text) => {
                        let counter: u128 = text.parse().map_err(|_| {
                            Failure::at(step, "session", "expect_revision must be a whole number")
                        })?;
                        Some(DesignRevision::from_counter(counter))
                    }
                };
                state.change(step, token, value, expected)?
            }
            "undo" => state.history(step, CommandHistoryDirection::Undo)?,
            "redo" => state.history(step, CommandHistoryDirection::Redo)?,
            "solve" => solve(step, &state.inputs, item)?,
            "render" => state.render(step, item)?,
            "draft" => state.draft(step, item)?,
            "inspect_draft_pieces" => state.inspect_draft_pieces(step, item)?,
            "export_pattern" => state.export_pattern(step, item)?,
            "check_profile_release" => state.check_profile_release(step, item)?.into_report(),
            "preview_release_manifest" => state.preview_release_manifest(step, item)?,
            "preview_quote_pack" => state.preview_quote_pack(step, item)?,
            "export_quote_pack" => state.export_quote_pack(step, item)?,
            "prepare_release" => state.prepare_release(step, item)?,
            "export" => state.export(step, item)?,
            "stage_profile" => state.stage_profile(step, item)?,
            "stage_profile_observation" => state.stage_profile_observation(step, item)?,
            "stage_profile_withdrawal" => state.stage_profile_withdrawal(step, item)?,
            "preview_profile_share" => state.read_profile_share(step, item, &[])?.into_value(),
            "prepare_profile_share" => state.prepare_profile_share(step, item)?,
            "save" => state.save(step)?,
            "reopen" => state.reopen(step)?,
            other => {
                return Err(Failure::at(
                    step,
                    "session",
                    format!("no step is named {other}"),
                ))
            }
        };
        let mut record = BTreeMap::new();
        record.insert("do".to_owned(), Value::Text(what.to_owned()));
        record.insert("result".to_owned(), result);
        record.insert("revision".to_owned(), Value::Text(state.revision_text()));
        record.insert(
            "step".to_owned(),
            Value::Int(i64::try_from(step).unwrap_or(i64::MAX)),
        );
        let history = state.history_change.take().map(history_record);
        if let Some(history) = &history {
            record.insert("history".to_owned(), history.clone());
        }
        self.next += 1;
        if history.is_some()
            || matches!(
                what,
                "change"
                    | "undo"
                    | "redo"
                    | "save"
                    | "reopen"
                    | "draft"
                    | "export_pattern"
                    | "export_quote_pack"
                    | "stage_profile"
                    | "stage_profile_observation"
                    | "stage_profile_withdrawal"
            )
        {
            self.state.record_trace(what, step, history);
        }
        Ok(Value::Object(record))
    }

    /// Exports a graded set and saves it in one operation for interactive callers.
    ///
    /// # Errors
    /// Either step can refuse. A refused save discards the files this export staged.
    pub fn save_graded_export(&mut self, export: &Value) -> Result<Value, Failure> {
        let verb = export
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text);
        if verb != Some("export_graded") {
            return Err(Failure::usage("a graded save needs an export_graded step"));
        }
        self.step_and_save(export)
    }

    /// Exports a single draft and saves its files together for interactive callers.
    ///
    /// # Errors
    /// The caller lacks an authority, the export refused or the project could not save.
    pub fn save_pattern_export(&mut self, export: &Value) -> Result<Value, Failure> {
        let verb = export
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text);
        if verb != Some("export_pattern") {
            return Err(Failure::usage("a draft save needs an export_pattern step"));
        }
        self.step_and_save(export)
    }

    /// Prepares and saves one complete unapproved release candidate for an interactive caller.
    ///
    /// # Errors
    /// Preparation or save was refused. A refused save discards the candidate's staged files.
    pub fn save_release_candidate(&mut self, request: &Value) -> Result<Value, Failure> {
        let verb = request
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text);
        if verb != Some("prepare_release") {
            return Err(Failure::usage(
                "a release candidate save needs a prepare_release step",
            ));
        }
        self.step_and_save(request)
    }

    /// Saves the checked quote JSON and printable document together for an interactive caller.
    /// # Errors
    /// The caller lacks an authority, the quote fails its checks or the project could not save.
    pub fn save_quote_pack(&mut self, request: &Value) -> Result<Value, Failure> {
        let verb = request
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text);
        if verb != Some("export_quote_pack") {
            return Err(Failure::usage(
                "a quote save needs an export_quote_pack step",
            ));
        }
        self.step_and_save(request)
    }

    /// Reads a candidate's exact manifest and members after checking their identities.
    ///
    /// # Errors
    /// Inspect authority is missing or the candidate is absent, incomplete or changed.
    pub fn release_candidate_files(&self, digest: &str) -> Result<Vec<(FilePath, &[u8])>, Failure> {
        if !self.state.authorities.contains(&CommandAuthority::Inspect) {
            return Err(Failure::inspection(
                "unauthorized",
                "reading release candidate files requires inspect authority",
            ));
        }
        read_candidate_files(&self.state.base, digest).map_err(|error| Failure::from(&error))
    }

    /// Stages a Factory Profile edition and saves it in one operation.
    ///
    /// # Errors
    /// Either step can refuse. A refused save discards the staged edition and its trace entry.
    pub fn save_profile_edition(&mut self, stage: &Value) -> Result<Value, Failure> {
        let verb = stage
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text);
        if verb != Some("stage_profile") {
            return Err(Failure::usage("a profile save needs a stage_profile step"));
        }
        self.step_and_save(stage)
    }

    /// Stages and saves one evidence observation through the same command bus as MCP.
    /// # Errors
    /// Either step can refuse. A refused save discards the staged ledger and trace entry.
    pub fn save_profile_observation(&mut self, stage: &Value) -> Result<Value, Failure> {
        let verb = stage
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text);
        if verb != Some("stage_profile_observation") {
            return Err(Failure::usage(
                "an observation save needs a stage_profile_observation step",
            ));
        }
        self.step_and_save(stage)
    }

    /// Stages and saves one withdrawal through the same command bus as MCP.
    /// # Errors
    /// Either step can refuse. A refused save discards the staged ledger and trace entry.
    pub fn save_profile_withdrawal(&mut self, stage: &Value) -> Result<Value, Failure> {
        let verb = stage
            .as_object()
            .and_then(|fields| fields.get("do"))
            .and_then(Value::as_text);
        if verb != Some("stage_profile_withdrawal") {
            return Err(Failure::usage(
                "a withdrawal save needs a stage_profile_withdrawal step",
            ));
        }
        self.step_and_save(stage)
    }

    fn step_and_save(&mut self, step: &Value) -> Result<Value, Failure> {
        let previous = self.state.base.clone();
        let before = self.next;
        let trace_len = self.state.trace.len();
        let save = Value::Object(BTreeMap::from([(
            "do".to_owned(),
            Value::Text("save".to_owned()),
        )]));
        let outcome = self
            .step(step)
            .and_then(|report| self.step(&save).map(|_| report));
        if outcome.is_err() {
            self.state.base = previous;
            self.next = before;
            self.state.trace.truncate(trace_len);
        }
        outcome
    }

    /// Every step that changed anything so far, and who took it.
    #[must_use]
    pub fn trace(&self) -> Value {
        Value::List(self.state.trace.clone())
    }

    /// Whether the project holds a file at this path, saved or waiting for the next save.
    #[must_use]
    pub fn has_file(&self, path: &str) -> bool {
        sc_store::FilePath::new(path).is_ok_and(|path| self.state.base.file(&path).is_some())
    }

    /// Returns the first occupied output of a pattern export, including its companion when used.
    #[must_use]
    pub fn occupied_pattern_export_path(&self, path: &str, format: Option<&str>) -> Option<String> {
        let record = matches!(
            format,
            Some(
                "dxf" | "pdf" | "profile_dxf_draft" | "profile_hpgl_draft" | "profile_pdf_preview"
            )
        )
        .then(|| format!("{path}.record.json"));
        std::iter::once(path)
            .chain(record.as_deref())
            .find(|path| self.has_file(path))
            .map(str::to_owned)
    }

    fn profile_edition_ledger(&self) -> Result<EvidenceLedger, Failure> {
        if !self.state.authorities.contains(&CommandAuthority::Inspect) {
            return Err(Failure::inspection(
                "unauthorized",
                "reading private profile editions needs the Inspect authority",
            ));
        }
        EvidenceLedger::load(&self.state.base).map_err(|refusals| {
            refusals.first().map_or_else(
                || {
                    Failure::inspection(
                        "profile_edition_unreadable",
                        "The evidence ledger could not be read.",
                    )
                },
                Failure::from,
            )
        })
    }

    /// Lists checked private Factory Profile editions and per-file diagnostics in the open project.
    ///
    /// # Errors
    /// The caller lacks Inspect authority or the evidence ledger could not be read.
    pub fn list_profile_editions(&self) -> Result<Value, Failure> {
        let ledger = self.profile_edition_ledger()?;
        let mut editions = BTreeMap::new();
        let mut diagnostics = Vec::new();
        for (path, bytes) in self.state.base.files() {
            let Some((_, edition)) = path
                .as_str()
                .strip_prefix("profiles/")
                .and_then(|tail| tail.strip_suffix(".json"))
                .and_then(|tail| tail.split_once('/'))
            else {
                continue;
            };
            if edition.contains('/') {
                continue;
            }
            match Session::<R>::checked_profile_edition(path, bytes, &ledger) {
                Ok(profile) => {
                    let value = Value::Object(BTreeMap::from([
                        (
                            "profile_id".to_owned(),
                            Value::Text(profile.profile_id.clone()),
                        ),
                        (
                            "schema_version".to_owned(),
                            Value::Text(SCHEMA_VERSION.to_owned()),
                        ),
                        (
                            "content_version".to_owned(),
                            Value::Text(profile.content_version.to_string()),
                        ),
                        ("path".to_owned(), Value::Text(path.to_string())),
                    ]));
                    editions.insert((profile.profile_id, profile.content_version), value);
                }
                Err(failure) => diagnostics.push(Value::Object(BTreeMap::from([
                    ("path".to_owned(), Value::Text(path.to_string())),
                    ("code".to_owned(), Value::Text(failure.code.to_owned())),
                    ("message".to_owned(), Value::Text(failure.message)),
                ]))),
            }
        }
        Ok(Value::Object(BTreeMap::from([
            (
                "editions".to_owned(),
                Value::List(editions.into_values().collect()),
            ),
            ("diagnostics".to_owned(), Value::List(diagnostics)),
        ])))
    }

    /// Reads one checked private Factory Profile edition in the open project by exact pin.
    ///
    /// # Errors
    /// The caller lacks Inspect authority or the pin, edition or evidence could not be verified.
    pub fn read_profile_edition(
        &self,
        profile_id: &str,
        edition: &str,
    ) -> Result<Profile, Failure> {
        let ledger = self.profile_edition_ledger()?;
        self.state.checked_profile_pin(profile_id, edition, &ledger)
    }

    /// Reads a saved edition's field states and badges for each exact observed claim.
    /// # Errors
    /// The caller needs Inspect authority and a valid edition and ledger.
    pub fn inspect_profile_uncertainty(
        &self,
        profile_id: &str,
        edition: &str,
    ) -> Result<Value, Failure> {
        let ledger = self.profile_edition_ledger()?;
        let profile = self
            .state
            .checked_profile_pin(profile_id, edition, &ledger)?;
        let fields = profile
            .parameters
            .iter()
            .map(|parameter| {
                Value::Object(BTreeMap::from([
                    ("parameter".to_owned(), parameter.to_value()),
                    (
                        "evidence_scopes".to_owned(),
                        Value::List(ledger.scopes_for(&profile, parameter)),
                    ),
                ]))
            })
            .collect();
        let format_options = crate::artifact_profile::profile_format_options(&profile);
        Ok(Value::Object(BTreeMap::from([
            ("profile_id".to_owned(), Value::Text(profile.profile_id)),
            (
                "content_version".to_owned(),
                Value::Text(profile.content_version.to_string()),
            ),
            ("fields".to_owned(), Value::List(fields)),
            ("format_options".to_owned(), Value::List(format_options)),
        ])))
    }

    /// Explains the format input policy for one pinned profile and supported artifact stage.
    /// # Errors
    /// The caller needs Inspect authority and a valid edition, target, stage and required fields.
    pub fn inspect_profile_format_policy(
        &self,
        profile_id: &str,
        edition: &str,
        target: &str,
        stage: &str,
    ) -> Result<Value, Failure> {
        let profile = self.read_profile_edition(profile_id, edition)?;
        crate::artifact_profile::inspect_profile_format_policy(&profile, target, stage)
            .map_err(|error| Failure::from(&error))
    }

    /// Lists observations eligible for citation by one field in an exact saved edition.
    /// # Errors
    /// The caller needs Inspect authority and a valid edition, ledger and declared field.
    pub fn list_profile_evidence(
        &self,
        profile_id: &str,
        edition: &str,
        field: &str,
    ) -> Result<Value, Failure> {
        let ledger = self.profile_edition_ledger()?;
        let profile = self
            .state
            .checked_profile_pin(profile_id, edition, &ledger)?;
        let parameter = profile
            .parameters
            .iter()
            .find(|parameter| parameter.name == field)
            .ok_or_else(|| {
                Failure::inspection(
                    "profile_evidence_parameter",
                    format!("The saved profile has no field named {field}."),
                )
            })?;
        let observations = ledger.observations_for(&profile, parameter);
        Ok(Value::Object(BTreeMap::from([
            ("profile_id".to_owned(), Value::Text(profile.profile_id)),
            (
                "content_version".to_owned(),
                Value::Text(profile.content_version.to_string()),
            ),
            ("parameter".to_owned(), Value::Text(field.to_owned())),
            ("observations".to_owned(), Value::List(observations)),
        ])))
    }

    /// Checks a new observation against its saved profile edition and the evidence ledger.
    /// # Errors
    /// The caller lacks the required authority, or the observation, edition or ledger link refused.
    pub fn preview_profile_observation(&self, args: &Value) -> Result<Value, Failure> {
        if !self.state.authorities.contains(&CommandAuthority::Propose) {
            return Err(Failure::inspection(
                "unauthorized",
                "previewing a Factory Profile observation needs the Propose authority",
            ));
        }
        let mut ledger = self.profile_edition_ledger()?;
        let observation = args
            .as_object()
            .filter(|fields| fields.len() == 1)
            .and_then(|fields| fields.get("observation"))
            .ok_or_else(|| {
                Failure::inspection("invalid_input", "Give one evidence observation.")
            })?;
        let record = self.state.check_profile_observation(&ledger, observation)?;
        let observation = record.to_value();
        ledger
            .append(record)
            .map_err(|error| Failure::from(&error))?;
        Ok(Value::Object(BTreeMap::from([
            (
                "path".to_owned(),
                Value::Text(EVIDENCE_LEDGER_PATH.to_owned()),
            ),
            ("observation".to_owned(), observation),
        ])))
    }

    /// Checks a proposed withdrawal and returns it with the original observation.
    /// # Errors
    /// The caller lacks the required authority, or the withdrawal or ledger link refused.
    pub fn preview_profile_withdrawal(&self, args: &Value) -> Result<Value, Failure> {
        if !self.state.authorities.contains(&CommandAuthority::Propose) {
            return Err(Failure::inspection(
                "unauthorized",
                "previewing an evidence withdrawal needs the Propose authority",
            ));
        }
        let mut ledger = self.profile_edition_ledger()?;
        let input = args
            .as_object()
            .filter(|fields| fields.len() == 1)
            .and_then(|fields| fields.get("revocation"))
            .ok_or_else(|| Failure::inspection("invalid_input", "Give one evidence withdrawal."))?;
        let record = read_profile_withdrawal(input)?;
        let subject = record.revokes().to_owned();
        let revocation = record.to_value();
        ledger
            .revoke(record)
            .map_err(|error| Failure::from(&error))?;
        let observation = ledger.observation(&subject).ok_or_else(|| {
            Failure::inspection(
                "evidence_link_missing",
                "The withdrawal has no observation.",
            )
        })?;
        Ok(Value::Object(BTreeMap::from([
            (
                "path".to_owned(),
                Value::Text(EVIDENCE_LEDGER_PATH.to_owned()),
            ),
            ("revocation".to_owned(), revocation),
            ("observation".to_owned(), observation.to_value()),
        ])))
    }

    /// Previews one typed field change on an exact private edition.
    ///
    /// # Errors
    /// Either required authority, the pinned edition, the proposed value or its content version refused.
    pub fn preview_profile_parameter(&self, args: &Value) -> Result<Value, Failure> {
        self.preview_profile_edit(
            args,
            "parameter",
            "Give the exact profile pin, the next content version and one parameter.",
            |mut candidate, value| {
                let replacement = Parameter::from_value(value).map_err(profile_edit_refusal)?;
                crate::profile_setup::apply_parameter_edit(&mut candidate, replacement)
                    .ok_or_else(|| {
                        Failure::inspection(
                            "profile_parameter",
                            "The guided requirement could not be prepared.",
                        )
                    })?;
                Ok(candidate.to_value())
            },
        )
    }

    /// Previews replacing one saved field's evidence citations.
    /// # Errors
    /// Either required authority, the pinned edition, the field, its citations or the next version refused.
    pub fn preview_profile_citations(&self, args: &Value) -> Result<Value, Failure> {
        self.preview_profile_edit(
            args,
            "citations",
            "Give the exact profile pin, the next content version and one citation change.",
            |mut candidate, value| {
                let invalid = || {
                    Failure::inspection(
                        "invalid_input",
                        "Give a saved parameter and its complete list of evidence IDs.",
                    )
                };
                let fields = value
                    .as_object()
                    .filter(|fields| fields.len() == 2)
                    .ok_or_else(invalid)?;
                let name = fields
                    .get("parameter")
                    .and_then(Value::as_text)
                    .ok_or_else(invalid)?;
                let evidence = fields
                    .get("evidence")
                    .and_then(Value::as_list)
                    .ok_or_else(invalid)?
                    .iter()
                    .map(|id| id.as_text().map(str::to_owned).ok_or_else(invalid))
                    .collect::<Result<_, _>>()?;
                let parameter = candidate
                    .parameters
                    .iter_mut()
                    .find(|parameter| parameter.name == name)
                    .ok_or_else(|| {
                        Failure::inspection(
                            "profile_evidence_parameter",
                            format!("The saved profile has no field named {name}."),
                        )
                    })?;
                parameter.evidence = evidence;
                Ok(candidate.to_value())
            },
        )
    }

    /// Previews the accepted artifact targets on a new edition of an exact private profile.
    ///
    /// # Errors
    /// Either required authority, the pinned edition, the proposed targets or the content version refused.
    pub fn preview_profile_targets(&self, args: &Value) -> Result<Value, Failure> {
        self.preview_profile_edit(
            args,
            "accepts",
            "Give the exact profile pin, the next content version and the accepted targets.",
            |mut candidate, value| {
                let invalid = || {
                    Failure::inspection(
                        "invalid_input",
                        "Give the accepted targets as a list of artifact names.",
                    )
                };
                candidate.accepts = value
                    .as_list()
                    .ok_or_else(invalid)?
                    .iter()
                    .map(|target| target.as_text().map(str::to_owned).ok_or_else(invalid))
                    .collect::<Result<_, _>>()?;
                Ok(candidate.to_value())
            },
        )
    }

    /// Previews replacement rules, retained rule IDs or a new choice or limit.
    ///
    /// # Errors
    /// Either required authority, the pinned edition, the proposed rules or the content version refused.
    pub fn preview_profile_rules(&self, args: &Value) -> Result<Value, Failure> {
        let fields = args.as_object();
        if fields.is_some_and(|fields| fields.contains_key("requirement")) {
            return self.preview_profile_edit(
                args,
                "requirement",
                "Give the exact profile pin, the next content version and the new rule requirement.",
                |mut candidate, value| {
                    let invalid = || {
                        Failure::inspection(
                            "invalid_input",
                            "Give a rule id, a declared field, its required value and a source. For a length give decimal millimetres and at_most or at_least. An accepted artifact is optional.",
                        )
                    };
                    let fields = value
                        .as_object()
                        .filter(|fields| {
                            fields.keys().all(|key| {
                                matches!(key.as_str(), "id" | "parameter" | "value" | "relation" | "source" | "artifact")
                            })
                        })
                        .ok_or_else(invalid)?;
                    let text = |key| fields.get(key).and_then(Value::as_text).ok_or_else(invalid);
                    let optional_text = |key| fields.get(key).map(|value| value.as_text().ok_or_else(invalid)).transpose();
                    let rule = crate::profile_setup::requirement_rule(
                        text("id")?,
                        text("parameter")?,
                        fields.get("value").ok_or_else(invalid)?,
                        optional_text("relation")?,
                        text("source")?,
                        optional_text("artifact")?,
                    )
                    .ok_or_else(invalid)?;
                    candidate.rules.push(rule);
                    Ok(candidate.to_value())
                },
            );
        }
        if fields.is_some_and(|fields| fields.contains_key("rule_ids")) {
            return self.preview_profile_edit(
                args,
                "rule_ids",
                "Give the exact profile pin, the next content version and the ordered rule IDs to retain.",
                |mut candidate, value| {
                    let ids = value.as_list().ok_or_else(|| {
                        Failure::inspection("invalid_input", "Give rule_ids as a list of rule names.")
                    })?;
                    let existing: BTreeMap<_, _> = candidate
                        .rules
                        .iter()
                        .map(|rule| (rule.id.as_str(), rule))
                        .collect();
                    candidate.rules = ids
                        .iter()
                        .enumerate()
                        .map(|(index, id)| {
                            let id = id.as_text().ok_or_else(|| {
                                Failure::inspection(
                                    "invalid_input",
                                    format!("rule_ids[{index}] must be a rule name."),
                                )
                            })?;
                            existing.get(id).copied().cloned().ok_or_else(|| {
                                Failure::inspection(
                                    "profile_constraint_unknown",
                                    format!("rule_ids[{index}]: the pinned edition has no rule named {id}."),
                                )
                            })
                        })
                        .collect::<Result<_, _>>()?;
                    Ok(candidate.to_value())
                },
            );
        }
        self.preview_profile_edit(
            args,
            "constraints_ast",
            "Give the exact profile pin, the next content version and a rule list, retained rule IDs or a new requirement.",
            |candidate, rules| {
                let Value::Object(mut fields) = candidate.to_value() else {
                    return Err(Failure::inspection(
                        "profile_edition",
                        "The proposed Factory Profile edition could not be read.",
                    ));
                };
                fields.insert("constraints_ast".to_owned(), rules.clone());
                Ok(Value::Object(fields))
            },
        )
    }

    fn preview_profile_edit(
        &self,
        args: &Value,
        edit_field: &str,
        invalid_input: &str,
        edit: impl FnOnce(Profile, &Value) -> Result<Value, Failure>,
    ) -> Result<Value, Failure> {
        if !self.state.authorities.contains(&CommandAuthority::Propose) {
            return Err(Failure::inspection(
                "unauthorized",
                "previewing a Factory Profile change needs the Propose authority",
            ));
        }
        let ledger = self.profile_edition_ledger()?;
        let invalid = || Failure::inspection("invalid_input", invalid_input);
        let fields = args
            .as_object()
            .filter(|fields| fields.len() == 4)
            .ok_or_else(invalid)?;
        let field = |key| fields.get(key).and_then(Value::as_text).ok_or_else(invalid);
        let previous = self.state.checked_profile_pin(
            field("profile_id")?,
            field("content_version")?,
            &ledger,
        )?;
        let next = ContentVersion::from_token(field("next_content_version")?).ok_or_else(|| {
            Failure::inspection(
                "profile_edition_pin",
                "Give the next content version as three whole numbers.",
            )
        })?;
        let mut candidate = previous.clone();
        candidate.content_version = next;
        let profile = edit(candidate, fields.get(edit_field).ok_or_else(invalid)?)?;
        let checked = Profile::read_with_ledger(&profile, &ledger).map_err(profile_edit_refusal)?;
        check_succession(&previous, &checked).map_err(|error| Failure::from(&error))?;
        let (path, _) = self.state.profile_save_contents(&checked)?;
        let mut report = BTreeMap::from([
            ("path".to_owned(), Value::Text(path.to_string())),
            ("profile".to_owned(), checked.to_value()),
            (
                "constraint_checks".to_owned(),
                profile_constraint_checks(&checked),
            ),
        ]);
        if matches!(edit_field, "constraints_ast" | "rule_ids" | "requirement") {
            report.insert(
                "rule_explanations".to_owned(),
                crate::profile_setup::rule_explanations(&checked),
            );
        }
        Ok(Value::Object(report))
    }

    /// The drafted pattern, or `None` when nothing has been drafted since the Design last changed.
    #[must_use]
    pub const fn pattern(&self) -> Option<&sc_artifacts::Pattern> {
        self.state.pattern.as_ref()
    }

    fn draft_for_inspection(
        &self,
        scope_error: &'static str,
    ) -> Result<(&sc_artifacts::Pattern, BTreeMap<String, Value>), Failure> {
        if !self.state.authorities.contains(&CommandAuthority::Inspect) {
            return Err(Failure::inspection(
                "unauthorized",
                "reading draft details needs the Inspect authority",
            ));
        }
        let drawing = self.pattern().ok_or_else(|| {
            Failure::inspection(
                "no_drawing",
                "draft the current revision before inspecting it",
            )
        })?;
        let description = self.state.document().ok_or_else(|| {
            Failure::inspection(
                scope_error,
                "the draft needs its current drawing description",
            )
        })?;
        Ok((drawing, description))
    }

    /// Reads the authored draft and published inventory at the authorized revision.
    ///
    /// # Errors
    /// The caller cannot inspect, or the Design has no readable draft source.
    pub fn inspect_draft_pieces(&self) -> Result<Value, Failure> {
        self.state.inspect_draft_pieces(self.next, &BTreeMap::new())
    }

    /// Checks the current draft's declared cut plan without preparing an artifact.
    /// Returns `None` when no piece declares cut instructions.
    ///
    /// # Errors
    /// The caller cannot inspect, no draft is available, or its cut instructions do not bind
    /// to the current drawing.
    pub fn draft_cut_plan(&self) -> Result<Option<Value>, Failure> {
        let (drawing, description) = self.draft_for_inspection("release_cut_scope_invalid")?;
        let evaluated = OnceCell::new();
        declared_cut_scope(drawing, &description, |piece, edge| {
            let lengths = evaluated
                .get_or_init(|| {
                    self.state
                        .lengths_for(self.next, Some(&description))
                        .map_err(|error| error.message)
                })
                .as_ref()
                .map_err(Clone::clone)?;
            crate::draft::check_fold_edge(lengths, &description, drawing, piece, edge)
        })
        .map(|checked| checked.map(|scope| scope.declaration.record))
        .map_err(|message| Failure::inspection("release_cut_scope_invalid", message))
    }

    /// Checks the current draft's material declarations and piece references.
    /// Returns `None` when the drawing description has no material scope.
    ///
    /// # Errors
    /// The caller cannot inspect, no draft is available, or the material scope is invalid.
    pub fn draft_materials(&self) -> Result<Option<Value>, Failure> {
        let (drawing, description) = self.draft_for_inspection("release_material_scope_invalid")?;
        declared_material_scope(drawing, &description)
            .map(|checked| checked.map(|scope| scope.record))
            .map_err(|message| Failure::inspection("release_material_scope_invalid", message))
    }

    /// Reads the current draft's assembly layer indices, keyed by piece name.
    /// A piece without a declaration or an inherited layer is absent from the map.
    ///
    /// # Errors
    /// The caller cannot inspect, no draft is available, or a layer declaration is invalid.
    pub fn draft_layer_indices(&self) -> Result<BTreeMap<String, i32>, Failure> {
        let (_, description) = self.draft_for_inspection("layer_index_invalid")?;
        crate::draft::assembly_layers(&description)
            .map_err(|message| Failure::inspection("layer_index_invalid", message))
    }

    /// Checks the current draft's declared size set against the drawn sample and its inputs.
    /// Returns `None` when the drawing description has no size set.
    ///
    /// # Errors
    /// The caller cannot inspect, no draft is available, or the size set is invalid.
    pub fn draft_size_set(&self) -> Result<Option<Value>, Failure> {
        let (drawing, description) = self.draft_for_inspection("release_size_scope_invalid")?;
        declared_size_scope(drawing, &description, &self.state.inputs)
            .map_err(|message| Failure::inspection("release_size_scope_invalid", message))
    }

    /// Evaluates and checks the current design for each concrete Factory Profile candidate.
    ///
    /// The result carries the drawing for the first candidate that passes. The check creates
    /// no artifact and keeps the session's current pattern and design revision.
    ///
    /// # Errors
    /// The caller cannot generate, no draft is available, or the profile cannot be solved.
    pub fn prepare_profile_draft(
        &self,
        profile: &Profile,
        target: &str,
        limits: Limits,
        max_candidates: usize,
    ) -> Result<PreparedProfileDraft, Failure> {
        let state = &self.state;
        if !state.authorities.contains(&CommandAuthority::Generate) {
            return Err(Failure::at(
                self.next,
                "unauthorized",
                "preparing a profile draft needs the Generate authority",
            ));
        }
        let fail = |message| Failure::at(self.next, "profile_draft", message);
        let description = state
            .document()
            .ok_or_else(|| fail("a profile draft needs a saved or current draft".to_owned()))?;
        let revision = state.revision_text();
        let mut drawing = None;
        let outcome = profile
            .check_candidates(Some(target), limits, max_candidates, |solution| {
                let candidate = state.check_profile_candidate(
                    self.next,
                    &description,
                    &revision,
                    &|piece, _, offset| check_offset_knife_radius(solution, piece, offset),
                )?;
                check_cutting_width(solution, &candidate)?;
                drawing = Some(candidate);
                Ok(())
            })
            .map_err(|error| fail(error.to_string()))?;
        Ok(PreparedProfileDraft { outcome, drawing })
    }

    /// The Design's revision.
    #[must_use]
    pub fn revision(&self) -> String {
        self.state.revision_text()
    }

    /// Each input's name and value in micrometres, in the session's order.
    #[must_use]
    pub fn inputs(&self) -> Vec<(String, i64)> {
        self.state
            .inputs
            .iter()
            .map(|input| (input.token.clone(), input.value.as_micrometres()))
            .collect()
    }

    /// Whether there is a change to undo.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.state.undo.is_empty()
    }

    /// Whether there is a change to redo.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.state.redo.is_empty()
    }
}

/// Reads the replay opening of a saved project through the project store.
///
/// Pass the opening to [`Running::open_as`] and issue a reopen step to restore the
/// saved revision, drawing recipe and command counters.
///
/// # Errors
/// The project does not exist, or its opening is unreadable.
pub fn saved_session_opening<R: Repository>(
    repository: R,
) -> Result<BTreeMap<String, Value>, Failure> {
    let failure = |error: ProjectError| match error {
        ProjectError::NoProject => Failure::inspection("no_project", error.to_string()),
        _ => Failure::session(error.to_string()),
    };
    let (mut store, _) = ProjectStore::open(repository).map_err(failure)?;
    let saved = store.load().map_err(failure)?.project;
    let design = saved
        .field("design")
        .and_then(Value::as_text)
        .ok_or_else(|| Failure::session("the project has no design identity"))?;
    let read = |name| {
        let path = FilePath::new(name).map_err(|error| Failure::session(error.to_string()))?;
        let bytes = saved
            .file(&path)
            .ok_or_else(|| Failure::session(format!("the project has no {name}")))?;
        std::str::from_utf8(bytes).map_err(|error| Failure::session(format!("{name}: {error}")))
    };
    let inputs = sc_store::parse(read("inputs.json")?)
        .map_err(|error| Failure::session(format!("inputs.json: {error}")))?;
    Ok(BTreeMap::from([
        ("format".to_owned(), Value::Int(FORMAT)),
        ("design".to_owned(), Value::Text(design.to_owned())),
        ("inputs".to_owned(), inputs),
        (
            "recipe".to_owned(),
            Value::Text(read("recipe.formula")?.to_owned()),
        ),
    ]))
}

/// Run a session against a project directory, and return the transcript.
///
/// # Errors
/// The first failure stops the session with a structured diagnostic. A step that failed changed nothing.
pub fn replay<R: Repository>(session: &Value, repository: R) -> Result<Value, Failure> {
    let mut running = Running::open(session, repository)?;
    let fields = session
        .as_object()
        .ok_or_else(|| Failure::session("a session must be an object"))?;
    let steps = field(fields, "steps")?
        .as_list()
        .ok_or_else(|| Failure::session("steps must be a list"))?;
    let mut transcript = Vec::new();
    for item in steps {
        transcript.push(running.step(item)?);
    }
    Ok(Value::List(transcript))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic)]
    use super::*;
    use sc_core::command::CommandResumeError;

    #[test]
    fn session_undo_stops_at_the_core_history_window() {
        let session = sc_store::parse(
            r#"{
            "format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "inputs":[{"token":"width","um":1}],"recipe":""
        }"#,
        )
        .expect("fixture session");
        let mut running = Running::open(&session, sc_store::MemoryRepository::new()).expect("open");
        let mut first_group = None;
        for width in 2..=(UNDO_DEPTH + 2) {
            let change = sc_store::parse(&format!(
                r#"{{"do":"change","token":"width","um":{width}}}"#
            ))
            .expect("change step");
            let record = running.step(&change).expect("accepted history entry");
            let fields = record.as_object().expect("change transcript");
            if width == 2 {
                first_group = running
                    .state
                    .undo
                    .front()
                    .map(|group| group.id().entity_id().to_string());
            }
            if width == UNDO_DEPTH + 2 {
                let history = fields
                    .get("history")
                    .and_then(Value::as_object)
                    .expect("reported history loss");
                assert_eq!(history["dropped_undo"].as_text(), first_group.as_deref());
            } else {
                assert!(!fields.contains_key("history"));
            }
        }
        let undo = sc_store::parse(r#"{"do":"undo"}"#).expect("undo step");
        for _ in 0..UNDO_DEPTH {
            running.step(&undo).expect("accepted undo");
        }
        let next_id = running.state.next_id;
        let error = running.step(&undo).expect_err("history window exhausted");
        assert_eq!(error.code(), "nothing_to_change");
        assert_eq!(running.state.next_id, next_id);
        let redo = running
            .state
            .redo
            .iter()
            .rev()
            .map(|group| Value::Text(group.id().entity_id().to_string()))
            .collect::<Vec<_>>();
        assert_eq!(redo.len(), UNDO_DEPTH);
        let changed =
            sc_store::parse(r#"{"do":"change","token":"width","um":500}"#).expect("new branch");
        let result = running.step(&changed).expect("commit new branch");
        let result = result.as_object().expect("change transcript");
        let history = result["history"].as_object().expect("branch report");
        assert_eq!(history["dropped_undo"], Value::Null);
        assert_eq!(history["discarded_redo"], Value::List(redo));
        let traced = running
            .state
            .trace
            .last()
            .and_then(Value::as_object)
            .expect("trace");
        assert_eq!(traced["history"], result["history"]);
    }

    fn bound_panel_session() -> (Value, Value) {
        let value = |text| sc_store::parse(text).expect("fixture JSON");
        let session = value(
            r#"{
            "format":1,"design":"01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "inputs":[{"token":"w","um":90000},{"token":"h","um":60000}],
            "recipe":"let a: length = 10 mm\n"
        }"#,
        );
        let draft = value(
            r#"{
            "do":"draft","style":"panel","size":"M","pieces":[{
                "name":"panel","quantity":1,"start":["zero","zero"],"layer_index":2,
                "edges":[
                    {"name":"bottom","to":["w","zero"],"width":"zero","corner":"miter"},
                    {"name":"right","to":["w","h"],"width":"zero","corner":"miter"},
                    {"name":"top","to":["zero","h"],"width":"zero","corner":"miter"},
                    {"name":"left","to":["zero","zero"],"width":"zero","corner":"miter"}],
                "grain":[[["a","a"],["a","h"]]],
                "cut_copies":[{"name":"one","orientation":"authored"}],
                "cut_instructions":{"cutting_side":"face","mirroring":"single",
                    "fold_edge":null,"fabric":"Main cloth","colorway":"natural"}
            }],
            "release_materials":{
                "declarations":[{"id":"0000000000000000000000000A",
                    "source":"0000000000000000000000000B","revision":7,"name":"Main cloth"}],
                "assignments":{"panel":{"material_id":"0000000000000000000000000A"}}
            }
        }"#,
        );
        (session, draft)
    }

    #[test]
    fn typed_material_edits_are_read_and_saved_from_the_current_snapshot() {
        use sc_core::command::{AssignMaterial, PieceSelection};
        use sc_core::ontology::MaterialAssignment;

        let value = |text| sc_store::parse(text).expect("fixture JSON");
        let (session, draft) = bound_panel_session();
        let mut running = Running::open(&session, sc_store::MemoryRepository::new()).expect("open");
        running.step(&draft).expect("publish initial panel");
        let state = &mut running.state;
        let panel = state
            .bus
            .state()
            .inputs()
            .structure()
            .pieces()
            .pieces()
            .first()
            .expect("panel");
        let selection = PieceSelection::new(vec![panel.id()]).expect("piece selection");
        let assignment = AssignMaterial::new(
            selection,
            MaterialAssignment::Unresolved("Choose lining".to_owned()),
        )
        .expect("valid unresolved intent");
        let group = CommandGroupId::from_entity_id(
            state
                .identities
                .issue(&mut state.next_id)
                .expect("group identity"),
        );
        let command = CommandIdempotencyKey::from_entity_id(
            state
                .identities
                .issue(&mut state.next_id)
                .expect("command identity"),
        );
        let context = CommandMutationContext::new(
            state.design,
            state.actor,
            state.revision(),
            command,
            Some(group),
        );
        let edit = CommandMutation::new(context, MutationPayload::AssignMaterial(assignment));
        let group = CommandMutationGroup::new(group, vec![edit]).expect("material group");
        let accepted = state.bus.commit_group(&group).expect("typed material edit");
        state.record_edit(group, accepted.entry().commit().history());
        state.pattern = None;
        let inspection = |running: &Running<sc_store::MemoryRepository>| {
            let report = running.inspect_draft_pieces().expect("current inspection");
            let source = report.as_object().expect("draft report")["release_materials"]
                .as_object()
                .expect("material scope");
            source["assignments"].as_object().expect("assignments")["panel"].clone()
        };
        let changed = value(r#"{"unresolved":"Choose lining"}"#);
        assert_eq!(inspection(&running), changed);
        running
            .step(&value(r#"{"do":"undo"}"#))
            .expect("undo material");
        assert_eq!(
            inspection(&running),
            value(r#"{"material_id":"0000000000000000000000000A"}"#)
        );
        running
            .step(&value(r#"{"do":"redo"}"#))
            .expect("redo material");
        assert_eq!(inspection(&running), changed);
        running
            .step(&value(r#"{"do":"draft"}"#))
            .expect("redraw current intent");
        let materials = running
            .draft_materials()
            .expect("drawn materials")
            .expect("material scope");
        let assignments = materials.as_object().expect("materials")["assignments"]
            .as_object()
            .expect("drawn assignments");
        assert_eq!(
            assignments["panel"].as_object().expect("drawn panel")["reason"].as_text(),
            Some("Choose lining")
        );
        running
            .step(&value(r#"{"do":"save"}"#))
            .expect("save material");
        running
            .step(&value(r#"{"do":"change","token":"w","um":0}"#))
            .expect("open the derived inventory");
        assert_eq!(inspection(&running), changed);
        running
            .step(&value(r#"{"do":"reopen"}"#))
            .expect("reopen material");
        assert_eq!(inspection(&running), changed);
    }

    #[test]
    fn typed_notch_inspection_follows_the_current_history_snapshot() {
        use sc_core::command::{AddNotch, CommandPreviewError};
        use sc_core::ontology::{EdgeAnchor, Param, Rational};

        let value = |text| sc_store::parse(text).expect("fixture JSON");
        let (session, draft) = bound_panel_session();
        let mut running = Running::open(&session, sc_store::MemoryRepository::new()).expect("open");
        running.step(&draft).expect("publish initial panel");
        let state = &mut running.state;
        let panel = state
            .bus
            .state()
            .inputs()
            .structure()
            .pieces()
            .pieces()
            .first()
            .expect("panel");
        let edge = panel
            .definition()
            .boundary
            .first()
            .expect("boundary edge")
            .edge;
        let param = Param::new(Rational::new(1, 3).expect("one third")).expect("edge parameter");
        let bindings = value(
            r#"{
          "style":"00000000000000000000000001",
          "sample":{"depth":"00000000000000000000000002","width":"00000000000000000000000003"},
          "production":{"depth":"00000000000000000000000004","width":"00000000000000000000000005"},
          "encoding":"00000000000000000000000006"
        }"#,
        );
        let notch = AddNotch::new(
            panel.id(),
            EdgeAnchor { edge, param },
            sc_artifacts::read_notch_profile_bindings(&bindings).expect("logical binding IDs"),
        );
        let group = CommandGroupId::from_entity_id(
            state
                .identities
                .issue(&mut state.next_id)
                .expect("group identity"),
        );
        let command = CommandIdempotencyKey::from_entity_id(
            state
                .identities
                .issue(&mut state.next_id)
                .expect("command identity"),
        );
        let context = CommandMutationContext::new(
            state.design,
            state.actor,
            state.revision(),
            command,
            Some(group),
        );
        let edit = CommandMutation::new(context, MutationPayload::AddNotch(notch));
        let group = CommandMutationGroup::new(group, vec![edit]).expect("notch group");
        let no_reserve = state
            .bus
            .commit_group(&group)
            .expect_err("requires a reserve");
        let CommandGroupCommitError::Preparation(issue) = no_reserve else {
            panic!("expected preparation refusal");
        };
        let CommandGroupPreviewError::Mutation { issue, .. } = *issue else {
            panic!("expected member refusal");
        };
        assert!(matches!(
            *issue,
            CommandPreviewError::Identity(IdError::Exhausted)
        ));

        let id = state
            .identities
            .issue(&mut state.next_id)
            .expect("reserved notch identity");
        state.bus = new_bus(
            state.bus.state().clone(),
            state.design,
            state.actor,
            state.identities,
            &state.authorities,
            vec![id],
        )
        .expect("fixture bus with an available identity");
        let accepted = state.bus.commit_group(&group).expect("typed notch commit");
        state.record_edit(group, accepted.entry().commit().history());
        state.pattern = None;
        let inspect = |running: &Running<sc_store::MemoryRepository>| {
            let report = running.inspect_draft_pieces().expect("current inspection");
            let model = report.as_object().expect("draft report")["published_model"]
                .as_object()
                .expect("published model");
            model.get("notches").expect("published notches").clone()
        };
        let record = inspect(&running);
        let notches = record.as_list().expect("notch list");
        let [row] = notches else { panic!("one notch") };
        let row = row.as_object().expect("notch row");
        assert_eq!(row["id"], Value::Text(id.to_string()));
        assert_eq!(row["piece_id"], Value::Text(notch.piece().to_string()));
        assert_eq!(row["at"].as_text(), Some("1/3"));
        let edge_ref = row["edge"].as_object().expect("edge reference");
        assert_eq!(edge_ref["creator"], Value::Text(edge.creator().to_string()));
        assert_eq!(edge_ref["tag"].as_int(), Some(i64::from(edge.tag().get())));
        assert_eq!(row["profile_bindings"], bindings);
        running
            .step(&value(r#"{"do":"undo"}"#))
            .expect("undo notch");
        assert_eq!(inspect(&running), Value::List(Vec::new()));
        running
            .step(&value(r#"{"do":"redo"}"#))
            .expect("redo notch");
        assert_eq!(inspect(&running), record);
    }

    #[test]
    fn structural_draft_is_current_across_reflow_replacement_and_reopen() {
        let value = |text| sc_store::parse(text).expect("fixture JSON");
        let (session, draft) = bound_panel_session();
        let mut running = Running::open(&session, sc_store::MemoryRepository::new()).expect("open");
        let snapshot = |running: &Running<sc_store::MemoryRepository>| {
            let state = &running.state;
            let request = CommandRequest::Query(CommandQuery::new(
                CommandSnapshotContext::new(state.design, state.actor, state.revision()),
                QueryPayload::GetPieceList,
            ));
            let CommandResult::PieceList(list) = state
                .bus
                .execute(&request)
                .expect("authorized structural inventory");
            let structure = state.bus.state().inputs().structure();
            (
                list.pieces()
                    .iter()
                    .map(|piece| piece.id())
                    .collect::<Vec<_>>(),
                structure
                    .cut_plan()
                    .copies()
                    .iter()
                    .map(|copy| copy.definition().id)
                    .collect::<Vec<_>>(),
                state.bus.state().draft_material_count(),
                structure.topology().registration_count(),
            )
        };
        running.step(&draft).expect("publish initial panel");
        let closed = snapshot(&running);
        assert_eq!(
            (closed.0.len(), closed.1.len(), closed.2, closed.3),
            (1, 1, 1, 8)
        );
        assert_eq!(running.state.revision(), DesignRevision::initial());
        running
            .step(&value(r#"{"do":"change","token":"w","um":110000}"#))
            .expect("reflow");
        assert_eq!(snapshot(&running), closed);

        running
            .step(&value(r#"{"do":"change","token":"w","um":0}"#))
            .expect("hold unworkable input");
        let open = snapshot(&running);
        assert_eq!((open.0.len(), open.1.len(), open.2, open.3), (0, 0, 0, 0));
        running
            .step(&value(r#"{"do":"undo"}"#))
            .expect("restore closed drawing");
        assert_eq!(snapshot(&running), closed);
        running
            .step(&value(r#"{"do":"redo"}"#))
            .expect("restore open drawing");
        assert_eq!(snapshot(&running), open);
        running
            .step(&value(r#"{"do":"undo"}"#))
            .expect("restore width");

        let Value::Object(mut incomplete) = draft else {
            panic!("draft object")
        };
        let Some(Value::List(pieces)) = incomplete.get_mut("pieces") else {
            panic!("authored pieces")
        };
        let Some(Value::Object(piece)) = pieces.first_mut() else {
            panic!("panel")
        };
        piece.remove("cut_copies");
        running
            .step(&Value::Object(incomplete))
            .expect("publish incomplete copy plan");
        assert_eq!(snapshot(&running), open);
        running
            .step(&value(r#"{"do":"undo"}"#))
            .expect("restore validated model");
        assert_eq!(snapshot(&running), closed);
        running
            .step(&value(r#"{"do":"save"}"#))
            .expect("save authored files");
        running
            .step(&value(r#"{"do":"reopen"}"#))
            .expect("recompose saved model");
        assert_eq!(snapshot(&running), closed);
    }

    #[test]
    fn authored_core_rows_survive_draft_replacement_reopen_and_history() {
        use sc_core::ontology::{
            AuthoredCutInstructions, AuthoredCutMirroring, AuthoredDeclaration, CuttingSide,
            MaterialAssignment,
        };

        let session = sc_store::parse(include_str!(
            "../../../conformance/reference-skirt/session.json"
        ))
        .expect("reference session");
        let authored = session
            .as_object()
            .and_then(|fields| fields.get("steps"))
            .and_then(Value::as_list)
            .expect("session steps")
            .iter()
            .filter_map(Value::as_object)
            .find(|fields| fields.get("do").and_then(Value::as_text) == Some("draft"))
            .expect("authored draft");
        let mut running =
            Running::open(&session, sc_store::MemoryRepository::new()).expect("opens");
        let read = |running: &Running<sc_store::MemoryRepository>| {
            let state = &running.state;
            let request = CommandRequest::Query(CommandQuery::new(
                CommandSnapshotContext::new(state.design, state.actor, state.revision()),
                QueryPayload::GetPieceList,
            ));
            let CommandResult::PieceList(list) =
                state.bus.execute(&request).expect("authorized snapshot");
            assert_eq!(list.revision(), &state.revision());
            list.authored_draft_pieces()
                .expect("typed authored rows")
                .to_vec()
        };
        running
            .step(&Value::Object(authored.clone()))
            .expect("initial draft");
        let original = read(&running);
        assert_eq!(original.len(), 5);
        assert!(original.iter().all(|piece| piece.id.is_some()));
        let step = |text| sc_store::parse(text).expect("replay step");
        running
            .step(&step(r#"{"do":"change","token":"hip_girth","um":1000000}"#))
            .expect("measurement edit");
        assert_eq!(read(&running), original);

        let mut replacement = authored.clone();
        let mut modified = original.clone();
        let Some(Value::List(pieces)) = replacement.get_mut("pieces") else {
            panic!("draft pieces");
        };
        let Some(Value::Object(front)) = pieces.first_mut() else {
            panic!("front piece");
        };
        front.insert("quantity".to_owned(), Value::Int(2));
        front.insert(
            "cut_instructions".to_owned(),
            step(
                r#"{
                "cutting_side":"wrong_side", "mirroring":"mirrored_pairs",
                "fold_edge":null, "fabric":"Main cloth", "colorway":"Natural"
            }"#,
            ),
        );
        replacement.insert(
            "release_materials".to_owned(),
            step(
                r#"{
                "declarations":[{"id":"0000000000000000000000000A",
                    "source":"0000000000000000000000000B","revision":7,"name":"Main cloth"}],
                "assignments":{"skirt_front":{"material_id":"0000000000000000000000000A"},
                    "skirt_back_left":{"unresolved":"Choose lining"}}
            }"#,
            ),
        );
        let front = modified.first_mut().expect("front row");
        front.quantity = 2;
        front.cut_instructions = AuthoredDeclaration::Declared(AuthoredCutInstructions {
            cutting_side: CuttingSide::WrongSide,
            mirroring: AuthoredCutMirroring::MirroredPairs,
            fold_edge: None,
            fabric: "Main cloth".to_owned(),
            colorway: "Natural".to_owned(),
        });
        front.material = AuthoredDeclaration::Declared(MaterialAssignment::Assigned(
            "0000000000000000000000000A"
                .parse()
                .expect("material identity"),
        ));
        modified
            .iter_mut()
            .find(|row| row.name == "skirt_back_left")
            .expect("mirrored back row")
            .material = AuthoredDeclaration::Declared(MaterialAssignment::Unresolved(
            "Choose lining".to_owned(),
        ));
        running
            .step(&Value::Object(replacement))
            .expect("replace cut quantity");
        assert_eq!(read(&running), modified);
        running
            .step(&step(r#"{"do":"undo"}"#))
            .expect("undo draft replacement");
        assert_eq!(read(&running), original);
        running
            .step(&step(r#"{"do":"redo"}"#))
            .expect("redo draft replacement");
        assert_eq!(read(&running), modified);
        running.step(&step(r#"{"do":"save"}"#)).expect("save");
        running.step(&step(r#"{"do":"reopen"}"#)).expect("reopen");
        assert_eq!(read(&running), modified);
    }

    fn parts() -> (
        sc_core::design::DesignGarment<DesignSources>,
        EntityId,
        CommandActorClaim,
        Identities,
    ) {
        let design = EntityId::from_bits(1 << 80);
        let identities = Identities::new(design);
        let inputs = [Input {
            token: "a".to_owned(),
            value: Length::ZERO,
        }];
        let garment = build(
            design,
            DesignRevision::from_counter(5),
            &inputs,
            "",
            "",
            None,
        )
        .expect("builds");
        (
            garment,
            design,
            CommandActorClaim::Human(identities.nth(21)),
            identities,
        )
    }

    fn sequence(count: u128) -> CommandAuditSequence {
        CommandAuditSequence::from_revision(DesignRevision::from_counter(count))
    }

    #[test]
    fn resuming_refuses_what_would_rewind_or_disagree() {
        let (garment, design, actor, identities) = parts();
        let mut bus = new_bus(
            garment,
            design,
            actor,
            identities,
            &[CommandAuthority::Inspect, CommandAuthority::Commit],
            vec![],
        )
        .expect("a bus");
        assert_eq!(
            bus.maximum_issued_revision(),
            Some(&DesignRevision::from_counter(5))
        );
        assert_eq!(
            bus.resume_issuance(DesignRevision::from_counter(4), sequence(1)),
            Err(CommandResumeError::BehindCurrent {
                current: DesignRevision::from_counter(5),
                maximum: DesignRevision::from_counter(4)
            })
        );
        assert_eq!(
            bus.maximum_issued_revision(),
            Some(&DesignRevision::from_counter(5)),
            "a refusal changes nothing"
        );

        bus.resume_issuance(DesignRevision::from_counter(9), sequence(3))
            .expect("resumes");
        assert_eq!(
            bus.maximum_issued_revision(),
            Some(&DesignRevision::from_counter(9))
        );
        assert_eq!(bus.audit_sequence(), Some(&sequence(3)));
        assert_eq!(
            bus.resume_issuance(DesignRevision::from_counter(20), sequence(4)),
            Err(CommandResumeError::AlreadyIssuing)
        );

        let (garment, _, _, _) = parts();
        let operator = LocalOperator {
            actor,
            grants: vec![],
        };
        let mut plain = CommandBus::new(garment, operator);
        assert_eq!(
            plain.resume_issuance(DesignRevision::from_counter(9), sequence(3)),
            Err(CommandResumeError::NoJournal)
        );
    }
}
