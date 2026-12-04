//! Shared questions for the guided Factory Profile setup.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use sc_constraints::{Comparison, Expr, Linear, Rule, Scope, TemplatePart, Value as Operand};
use sc_profiles::{
    decimal_text, parse_decimal, ContentVersion, Effect, Kind, ParamValue, Parameter, Profile,
    Resolve, Stage, State, TargetSystem, ACCEPTS, NOTCH_CODES, PARAMETERS, PEN_FUNCTIONS,
    SCHEMA_VERSION,
};
use sc_store::Value;
use std::collections::BTreeMap;

const MESSAGES: &str = include_str!("../locales/en/profile.ftl");

/// An explicit setup choice, before it becomes a profile parameter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Answer {
    /// A named choice in the profile's registered vocabulary.
    Symbol(&'static str),
    /// A yes-or-no choice.
    Bool(bool),
}

impl Answer {
    fn parameter(self) -> ParamValue {
        match self {
            Self::Symbol(token) => ParamValue::Symbol(token.to_owned()),
            Self::Bool(value) => ParamValue::Bool(value),
        }
    }

    fn operand(self) -> Operand {
        match self {
            Self::Symbol(token) => Operand::Symbol(token.to_owned()),
            Self::Bool(value) => Operand::Bool(value),
        }
    }

    fn wire_value(self) -> Value {
        match self {
            Self::Symbol(token) => Value::Text(token.to_owned()),
            Self::Bool(value) => Value::Bool(value),
        }
    }
}

/// A question about one named DXF requirement.
#[derive(Debug)]
pub struct Question {
    /// The stable Factory Profile parameter name.
    pub field: &'static str,
    kind: Kind,
    /// The message key for the question.
    pub prompt: &'static str,
    /// The message key for the field's short label.
    pub label: &'static str,
    rule: &'static str,
    /// The message key and typed value for each explicit answer.
    pub options: &'static [(&'static str, Answer)],
}

/// Product questions for a single-size named-layer DXF draft.
pub const QUESTIONS: [Question; 4] = [
    Question {
        field: "units",
        kind: Kind::Enum,
        prompt: "profile_units_question",
        label: "profile_units_label",
        rule: "factory-drawing-units",
        options: &[
            ("profile_millimetres", Answer::Symbol("mm")),
            ("profile_centimetres", Answer::Symbol("cm")),
        ],
    },
    Question {
        field: "dxf_version_target",
        kind: Kind::Enum,
        prompt: "profile_dxf_question",
        label: "profile_dxf_label",
        rule: "factory-dxf-version",
        options: &[
            ("profile_r12", Answer::Symbol("r12")),
            ("profile_r13", Answer::Symbol("r13")),
            ("profile_r2000", Answer::Symbol("r2000")),
        ],
    },
    Question {
        field: "cut_sew_swap",
        kind: Kind::Bool,
        prompt: "profile_lines_question",
        label: "profile_lines_label",
        rule: "factory-cut-layer",
        options: &[
            ("profile_cut_boundary", Answer::Bool(false)),
            ("profile_sew_boundary", Answer::Bool(true)),
        ],
    },
    Question {
        field: "seam_allowance_policy",
        kind: Kind::Enum,
        prompt: "profile_allowance_question",
        label: "profile_allowance_label",
        rule: "factory-seam-allowance",
        options: &[
            ("profile_allowance_in_drawing", Answer::Symbol("included")),
            ("profile_allowance_at_factory", Answer::Symbol("excluded")),
        ],
    },
];

/// Loads the English messages for the guided setup.
#[must_use]
pub fn messages() -> Option<FluentBundle<FluentResource>> {
    let resource = FluentResource::try_new(MESSAGES.to_owned()).ok()?;
    let mut messages = FluentBundle::new(vec!["en".parse().ok()?]);
    messages.add_resource(resource).ok()?;
    messages.set_use_isolating(false);
    Some(messages)
}

/// Renders a setup message, with its own localized labels and arguments.
#[must_use]
pub fn render(
    messages: &FluentBundle<FluentResource>,
    id: &str,
    arguments: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let pattern = messages.get_message(id)?.value()?;
    let mut problems = Vec::new();
    let message = messages.format_pattern(pattern, arguments, &mut problems);
    problems.is_empty().then(|| message.into_owned())
}

/// Gives the guided setup message key for an edition conflict.
#[must_use]
pub fn save_error_key(code: &str) -> Option<&'static str> {
    match code {
        "profile_change_without_version" | "profile_version_without_change" => {
            Some("profile_version_conflict")
        }
        "stale_project" => Some("stale_project"),
        _ => None,
    }
}

fn form_choice(label: Value, value: Value) -> Value {
    Value::Object(BTreeMap::from([
        ("label".to_owned(), label),
        ("value".to_owned(), value),
    ]))
}

fn parameter_copy(name: &str) -> Option<(&'static str, &'static str)> {
    if let Some(question) = QUESTIONS.iter().find(|question| question.field == name) {
        return Some((question.label, question.prompt));
    }
    Some(match name {
        "notch_geometry" => ("profile_production_notch_label", "profile_notch_hint"),
        "sample_notch_geometry" => ("profile_sample_notch_label", "profile_notch_hint"),
        "spline_policy" => ("profile_spline_label", "profile_spline_hint"),
        "shrinkage_xy_pct" => ("profile_shrinkage_label", "profile_shrinkage_hint"),
        "max_cutting_width_mm" => ("profile_width_label", "profile_width_hint"),
        "piece_block_required" => ("profile_piece_block_label", "profile_piece_block_hint"),
        "hpgl_pens" => ("profile_pens_label", "profile_pens_hint"),
        "min_knife_radius_mm" => ("profile_radius_label", "profile_radius_hint"),
        "notch_encoding" => (
            "profile_notch_encoding_label",
            "profile_notch_encoding_hint",
        ),
        _ => return None,
    })
}

fn parameter_choice_key(name: &str, answer: Answer) -> Option<&'static str> {
    if let Some(question) = QUESTIONS.iter().find(|question| question.field == name) {
        return question
            .options
            .iter()
            .find(|(_, value)| *value == answer)
            .map(|(key, _)| *key);
    }
    Some(match (name, answer) {
        (_, Answer::Bool(false)) => "profile_answer_no",
        (_, Answer::Bool(true)) => "profile_answer_yes",
        ("spline_policy", Answer::Symbol("explode_bulge")) => "profile_spline_bulge",
        ("spline_policy", Answer::Symbol("flatten_chord_0.1mm")) => "profile_spline_flatten",
        ("notch_encoding", Answer::Symbol("coded_point")) => "profile_notch_coded",
        ("notch_encoding", Answer::Symbol("drawn_geometry")) => "profile_notch_drawn",
        _ => return None,
    })
}

/// Describes the registered profile fields for a guided parameter editor.
#[must_use]
pub fn describe_parameters() -> Option<Value> {
    let messages = messages()?;
    let localized = |key: &str| render(&messages, key, None).map(Value::Text);
    let parameters = PARAMETERS
        .iter()
        .map(|spec| {
            let (label, hint) = parameter_copy(spec.name)?;
            let answers = match spec.kind {
                Kind::Enum => spec.tokens.iter().copied().map(Answer::Symbol).collect(),
                Kind::Bool => vec![Answer::Bool(false), Answer::Bool(true)],
                _ => Vec::new(),
            };
            let choices = answers
                .into_iter()
                .map(|answer| {
                    let key = parameter_choice_key(spec.name, answer)?;
                    Some(form_choice(localized(key)?, answer.wire_value()))
                })
                .collect::<Option<Vec<_>>>()?;
            let mut fields = BTreeMap::from([
                ("field".to_owned(), Value::Text(spec.name.to_owned())),
                ("label".to_owned(), localized(label)?),
                ("hint".to_owned(), localized(hint)?),
                ("kind".to_owned(), Value::Text(spec.kind.token().to_owned())),
                (
                    "permits_domain".to_owned(),
                    Value::Bool(spec.kind.permits_domain()),
                ),
                (
                    "requires_domain".to_owned(),
                    Value::Bool(spec.kind == Kind::Enum),
                ),
                ("positive".to_owned(), Value::Bool(spec.positive)),
                ("choices".to_owned(), Value::List(choices)),
            ]);
            if spec.transformation {
                fields.insert(
                    "transformation_stage".to_owned(),
                    Value::Text(Stage::PostGradePreExport.token().to_owned()),
                );
            }
            Some(Value::Object(fields))
        })
        .collect::<Option<Vec<_>>>()?;
    let notch_shapes = NOTCH_CODES
        .iter()
        .map(|code| {
            let key = format!("profile_notch_shape_{}", code.to_ascii_lowercase());
            Some(form_choice(
                localized(&key)?,
                Value::Text((*code).to_owned()),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    let pen_functions = PEN_FUNCTIONS
        .iter()
        .map(|function| {
            let key = format!("profile_pen_{function}");
            Some(form_choice(
                localized(&key)?,
                Value::Text((*function).to_owned()),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    let artifact_targets = ACCEPTS
        .iter()
        .map(|target| {
            let key = format!("profile_target_{}", target.replace('-', "_"));
            Some(form_choice(
                localized(&key)?,
                Value::Text((*target).to_owned()),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Value::Object(BTreeMap::from([
        (
            "schema_version".to_owned(),
            Value::Text(SCHEMA_VERSION.to_owned()),
        ),
        ("parameters".to_owned(), Value::List(parameters)),
        ("notch_shapes".to_owned(), Value::List(notch_shapes)),
        ("pen_functions".to_owned(), Value::List(pen_functions)),
        ("artifact_targets".to_owned(), Value::List(artifact_targets)),
    ])))
}

/// Describes the four questions and choices without opening a project.
#[must_use]
pub fn describe() -> Option<Value> {
    let messages = messages()?;
    let localized = |key| render(&messages, key, None).map(Value::Text);
    let identity = [
        ("profile_id", "profile_name_label", Some("profile_name")),
        (
            "content_version",
            "profile_edition_label",
            Some("profile_edition"),
        ),
        ("vendor", "profile_vendor_label", None),
        ("product", "profile_product_label", None),
        (
            "receiver_version",
            "profile_receiver_edition_label",
            Some("profile_receiver_edition"),
        ),
    ]
    .into_iter()
    .map(|(field, label, hint)| {
        let mut fields = BTreeMap::from([
            ("field".to_owned(), Value::Text(field.to_owned())),
            ("label".to_owned(), localized(label)?),
        ]);
        if let Some(hint) = hint {
            fields.insert("hint".to_owned(), localized(hint)?);
        }
        Some(Value::Object(fields))
    })
    .collect::<Option<Vec<_>>>()?;
    let mut questions = Vec::new();
    for question in QUESTIONS {
        let choice = |key, value| Some(form_choice(localized(key)?, value));
        let mut choices = question
            .options
            .iter()
            .map(|(key, answer)| choice(*key, answer.wire_value()))
            .collect::<Option<Vec<_>>>()?;
        choices.push(choice("profile_unknown", Value::Null)?);
        questions.push(Value::Object(BTreeMap::from([
            ("field".to_owned(), Value::Text(question.field.to_owned())),
            ("label".to_owned(), localized(question.label)?),
            ("prompt".to_owned(), localized(question.prompt)?),
            ("choices".to_owned(), Value::List(choices)),
        ])));
    }
    Some(Value::Object(BTreeMap::from([
        (
            "artifact".to_owned(),
            Value::Text(sc_artifacts::TARGET.to_owned()),
        ),
        ("identity".to_owned(), Value::List(identity)),
        ("questions".to_owned(), Value::List(questions)),
        (
            "choose_answer".to_owned(),
            localized("profile_choose_answer")?,
        ),
        (
            "required_value".to_owned(),
            localized("profile_required_value")?,
        ),
        (
            "blocks_release".to_owned(),
            localized("profile_blocks_release")?,
        ),
    ])))
}

/// Parses the short name used for versioned private editions.
#[must_use]
pub fn profile_name(text: &str) -> Option<String> {
    let mut bytes = text.bytes();
    let starts_with_letter = bytes.next().is_some_and(|byte| byte.is_ascii_lowercase());
    (starts_with_letter
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'))
    .then(|| text.to_owned())
}

/// Parses a canonical three-number content version.
#[must_use]
pub fn edition(text: &str) -> Option<ContentVersion> {
    let mut parts = text.split('.').map(|part| {
        let canonical = !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part.len() == 1 || !part.starts_with('0'));
        canonical.then(|| part.parse::<u32>().ok()).flatten()
    });
    let version = ContentVersion(parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// Parses a nonempty receiver name without control characters.
#[must_use]
pub fn printable(text: &str) -> Option<String> {
    (!text.is_empty() && text.chars().all(|character| !character.is_control()))
        .then(|| text.to_owned())
}

/// Parses a receiver version or a version family.
#[must_use]
pub fn receiver_edition(text: &str) -> Option<String> {
    let core = text.strip_suffix(".x").unwrap_or(text);
    core.split('.')
        .all(|part| {
            !part.is_empty() && part != "x" && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
        .then(|| text.to_owned())
}

/// One edition's identity and responses to the named DXF setup.
#[derive(Debug)]
pub struct Setup {
    /// The private profile's short name.
    pub profile_id: String,
    /// The edition to preview.
    pub content_version: ContentVersion,
    /// The receiving software named by the operator.
    pub system: TargetSystem,
    /// Responses in question order. An open answer holds no value.
    pub answers: [Option<Answer>; QUESTIONS.len()],
}

impl Setup {
    /// Builds the edition with the declared domain, rules and open answers.
    #[must_use]
    pub fn build(self, messages: &FluentBundle<FluentResource>) -> Option<Profile> {
        let mut parameters = Vec::new();
        let mut rules = Vec::new();
        for (question, answer) in QUESTIONS.into_iter().zip(self.answers) {
            if let Some(answer) = answer {
                rules.push(guided_rule(&question, answer, messages)?);
            }
            parameters.push(Parameter {
                name: question.field.to_owned(),
                kind: question.kind,
                domain: question
                    .options
                    .iter()
                    .map(|(_, option)| option.parameter())
                    .collect(),
                state: if answer.is_some() {
                    State::Known
                } else {
                    State::Unknown
                },
                value: answer.map(Answer::parameter),
                default: None,
                evidence: Vec::new(),
                resolve: answer.is_none().then_some(Resolve::AskHuman),
                artifact_effect: answer.is_none().then_some(Effect::BlocksRelease),
                transformation_stage: None,
                provenance: None,
            });
        }
        Some(Profile {
            profile_id: self.profile_id,
            content_version: self.content_version,
            system: self.system,
            accepts: vec![sc_artifacts::TARGET.to_owned()],
            parameters,
            logical_bindings: BTreeMap::new(),
            rules,
        })
    }
}

fn guided_rule(
    question: &Question,
    answer: Answer,
    messages: &FluentBundle<FluentResource>,
) -> Option<Rule> {
    let (label, _) = question
        .options
        .iter()
        .find(|(_, option)| *option == answer)?;
    let mut labels = FluentArgs::new();
    labels.set("field", render(messages, question.label, None)?);
    labels.set("answer", render(messages, label, None)?);
    let template = render(messages, "profile_rule", Some(&labels))?;
    let mut rule = Rule::hard(
        question.rule,
        vec![TemplatePart::Text(template)],
        Expr::Is(question.field.to_owned(), answer.operand()),
    );
    rule.scope = Scope::Artifact(sc_artifacts::TARGET.to_owned());
    rule.provenance
        .push(render(messages, "profile_rule_source", None)?);
    Some(rule)
}

pub(crate) fn requirement_rule(
    id: &str,
    field: &str,
    value: &Value,
    relation: Option<&str>,
    source: &str,
    target: Option<&str>,
) -> Option<Rule> {
    let spec = PARAMETERS.iter().find(|spec| spec.name == field)?;
    let messages = messages()?;
    let (label, _) = parameter_copy(field)?;
    let mut labels = FluentArgs::new();
    labels.set("field", render(&messages, label, None)?);
    let (condition, message) = if spec.kind == Kind::F32 {
        let (comparison, message) = match relation? {
            "at_most" => (Comparison::AtMost, "profile_limit_at_most"),
            "at_least" => (Comparison::AtLeast, "profile_limit_at_least"),
            _ => return None,
        };
        let limit = parse_decimal(value.as_text()?)?;
        labels.set("limit", decimal_text(limit)?);
        (
            Expr::Compare(
                comparison,
                Linear::var(field),
                Linear::constant(limit, Some("mm")),
            ),
            message,
        )
    } else {
        let answer = match (spec.kind, value, relation) {
            (Kind::Bool, Value::Bool(value), None) => Answer::Bool(*value),
            (Kind::Enum, Value::Text(value), None) => Answer::Symbol(
                spec.tokens
                    .iter()
                    .copied()
                    .find(|token| *token == value.as_str())?,
            ),
            _ => return None,
        };
        let choice = parameter_choice_key(field, answer)?;
        labels.set("answer", render(&messages, choice, None)?);
        (
            Expr::Is(field.to_owned(), answer.operand()),
            "profile_choice_requirement",
        )
    };
    let template = render(&messages, message, Some(&labels))?;
    let mut rule = Rule::hard(id, vec![TemplatePart::Text(template)], condition);
    if let Some(target) = target {
        rule.scope = Scope::Artifact(target.to_owned());
    }
    rule.provenance.push(printable(source.trim())?);
    Some(rule)
}

pub(crate) fn apply_parameter_edit(profile: &mut Profile, replacement: Parameter) -> Option<()> {
    let Some(index) = profile
        .parameters
        .iter()
        .position(|parameter| parameter.name == replacement.name)
    else {
        profile.parameters.push(replacement);
        return Some(());
    };
    let previous = &profile.parameters[index];
    if let Some(question) = QUESTIONS
        .iter()
        .find(|question| question.field == previous.name)
    {
        let answer_for = |parameter: &Parameter| {
            question
                .options
                .iter()
                .find(|(_, answer)| parameter.value.as_ref() == Some(&answer.parameter()))
                .map(|(_, answer)| *answer)
        };
        if previous.state == State::Known {
            if let Some(answer) = answer_for(previous) {
                let messages = messages()?;
                let generated = guided_rule(question, answer, &messages)?;
                if let Some(at) = profile.rules.iter().position(|rule| *rule == generated) {
                    if replacement.state == State::Known {
                        profile.rules[at] =
                            guided_rule(question, answer_for(&replacement)?, &messages)?;
                    } else {
                        profile.rules.remove(at);
                    }
                }
            }
        }
    }
    profile.parameters[index] = replacement;
    Some(())
}

/// The setup field and diagnostic produced by a refused preview.
#[derive(Debug)]
pub struct PreviewError {
    /// The identity field or question that needs attention.
    pub field: &'static str,
    message: &'static str,
}

impl PreviewError {
    /// Renders the field's diagnostic with the setup messages.
    #[must_use]
    pub fn explanation(&self) -> String {
        messages()
            .and_then(|messages| render(&messages, self.message, None))
            .unwrap_or_else(|| "The Factory Profile setup could not be prepared.".to_owned())
    }
}

fn required<T>(
    fields: &BTreeMap<String, Value>,
    field: &'static str,
    message: &'static str,
    parse: impl FnOnce(&str) -> Option<T>,
) -> Result<T, PreviewError> {
    fields
        .get(field)
        .and_then(Value::as_text)
        .map(str::trim)
        .and_then(parse)
        .ok_or(PreviewError { field, message })
}

/// Forms a private edition from setup answers before any project save.
///
/// # Errors
/// An identity or answer is absent or invalid, or the setup messages cannot be read.
pub fn preview(args: &Value) -> Result<Profile, PreviewError> {
    let fields = args
        .as_object()
        .filter(|fields| fields.len() <= 6)
        .ok_or(PreviewError {
            field: "profile",
            message: "profile_setup_input_invalid",
        })?;
    let profile_id = required(fields, "profile_id", "profile_name_invalid", profile_name)?;
    let content_version = required(
        fields,
        "content_version",
        "profile_edition_invalid",
        edition,
    )?;
    let vendor = required(fields, "vendor", "profile_setup_vendor_required", printable)?;
    let product = required(
        fields,
        "product",
        "profile_setup_product_required",
        printable,
    )?;
    let version = required(
        fields,
        "receiver_version",
        "profile_receiver_edition_invalid",
        receiver_edition,
    )?;
    let selected = fields
        .get("answers")
        .and_then(Value::as_object)
        .filter(|answers| answers.len() <= QUESTIONS.len())
        .ok_or(PreviewError {
            field: "answers",
            message: "profile_setup_answers_required",
        })?;
    let mut answers = [None; QUESTIONS.len()];
    for (question, answer) in QUESTIONS.into_iter().zip(&mut answers) {
        let value = selected.get(question.field).ok_or(PreviewError {
            field: question.field,
            message: "profile_setup_answer_required",
        })?;
        if *value != Value::Null {
            *answer = Some(
                question
                    .options
                    .iter()
                    .find(|(_, option)| option.wire_value() == *value)
                    .map(|(_, option)| *option)
                    .ok_or(PreviewError {
                        field: question.field,
                        message: "profile_setup_answer_invalid",
                    })?,
            );
        }
    }
    let setup = Setup {
        profile_id,
        content_version,
        system: TargetSystem {
            vendor,
            product,
            version_range: vec![version],
        },
        answers,
    };
    messages()
        .and_then(|messages| setup.build(&messages))
        .ok_or(PreviewError {
            field: "profile",
            message: "profile_setup_unavailable",
        })
}

/// Returns the edition or field-linked diagnostic for an interactive profile editor.
#[must_use]
pub fn editor_preview(args: &Value) -> Value {
    let (key, value) = match preview(args) {
        Ok(profile) => ("profile", profile.to_value()),
        Err(error) => (
            "diagnostic",
            Value::Object(BTreeMap::from([
                ("field".to_owned(), Value::Text(error.field.to_owned())),
                ("message".to_owned(), Value::Text(error.explanation())),
            ])),
        ),
    };
    Value::Object(BTreeMap::from([(key.to_owned(), value)]))
}

/// Reads an interactive parameter change and converts decimal pen fields into exact integers.
///
/// Text input lets the shells hold pen numbers beyond JavaScript's safe integer range.
/// Unrecognized values remain intact so the profile validator can report the field that refused.
///
/// # Errors
/// The request could not be read as StitchCAD text.
pub fn parse_parameter_editor_input(input: &str) -> Result<Value, sc_store::TextError> {
    let mut change = sc_store::parse(input)?;
    let Value::Object(fields) = &mut change else {
        return Ok(change);
    };
    let Some(Value::Object(parameter)) = fields.get_mut("parameter") else {
        return Ok(change);
    };
    if parameter.get("type").and_then(Value::as_text) != Some(Kind::PenMap.token()) {
        return Ok(change);
    }
    for field in ["value", "default"] {
        if let Some(Value::Object(pens)) = parameter.get_mut(field) {
            for pen in pens.values_mut() {
                if let Some(number) = pen.as_text().and_then(|text| text.parse::<i64>().ok()) {
                    *pen = Value::Int(number);
                }
            }
        }
    }
    Ok(change)
}

/// Reads observation form data without sending exact values through a floating-point parser.
/// # Errors
/// The request or a structured field could not be read as StitchCAD text.
pub fn parse_observation_editor_input(input: &str) -> Result<Value, String> {
    let read = |text: &str, field: &str| {
        sc_store::parse(text).map_err(|error| format!("{field} could not be read. {error}"))
    };
    let mut request = read(input, "The observation request")?;
    let Value::Object(ref mut fields) = request else {
        return Ok(request);
    };
    let Some(Value::Object(observation)) = fields.get_mut("observation") else {
        return Ok(request);
    };
    for (field, label) in [
        ("import_settings", "Import settings"),
        ("artifact_hashes", "Artifact digests"),
    ] {
        if let Some(value) = observation.get_mut(field) {
            if let Some(text) = value.as_text() {
                *value = read(text, label)?;
            }
        }
    }
    let Some(Value::Object(claim)) = observation.get_mut("claim") else {
        return Ok(request);
    };
    let kind = claim
        .get("parameter")
        .and_then(Value::as_text)
        .and_then(|field| PARAMETERS.iter().find(|spec| field == spec.name))
        .map(|spec| spec.kind);
    if let Some(value) = claim.get_mut("value") {
        if let Some(text) = value.as_text() {
            match kind {
                Some(Kind::F32) => {
                    if let Ok(number) = text.parse::<i64>() {
                        *value = Value::Int(number);
                    }
                }
                Some(Kind::Vec2f | Kind::NotchSpec | Kind::PenMap) => {
                    *value = read(text, "The observed value")?;
                }
                _ => {}
            }
        }
    }
    Ok(request)
}

/// Keeps the canonical edition associated with an interactive parameter preview.
#[derive(Debug)]
pub struct ParameterReview(ReviewedValue);

impl ParameterReview {
    /// Returns the canonical edition and its display report with the token needed for saving.
    #[must_use]
    pub fn from_preview(preview: Value) -> Option<(Self, Value)> {
        let (review, display) = ReviewedValue::from_preview(preview, "profile")?;
        Some((Self(review), display))
    }

    /// Resolves the token against this review's canonical edition.
    #[must_use]
    pub fn profile_for(&self, token: &str) -> Option<&Value> {
        self.0.value_for(token)
    }
}

/// Keeps the canonical record associated with an interactive observation preview.
#[derive(Debug)]
pub struct ObservationReview(ReviewedValue);

impl ObservationReview {
    /// Returns the canonical observation and its display report with the token needed for saving.
    #[must_use]
    pub fn from_preview(preview: Value) -> Option<(Self, Value)> {
        let (review, display) = ReviewedValue::from_preview(preview, "observation")?;
        Some((Self(review), display))
    }

    /// Resolves the token against this review's canonical observation.
    #[must_use]
    pub fn observation_for(&self, token: &str) -> Option<&Value> {
        self.0.value_for(token)
    }
}

/// Keeps the canonical withdrawal associated with an interactive evidence review.
#[derive(Debug)]
pub struct WithdrawalReview(ReviewedValue);

impl WithdrawalReview {
    /// Returns the canonical withdrawal and its display report with the token needed for saving.
    #[must_use]
    pub fn from_preview(preview: Value) -> Option<(Self, Value)> {
        let (review, display) = ReviewedValue::from_preview(preview, "revocation")?;
        Some((Self(review), display))
    }

    /// Resolves the token against this review's canonical withdrawal.
    #[must_use]
    pub fn revocation_for(&self, token: &str) -> Option<&Value> {
        self.0.value_for(token)
    }
}

#[derive(Debug)]
struct ReviewedValue {
    token: String,
    value: Value,
}

impl ReviewedValue {
    fn from_preview(preview: Value, field: &str) -> Option<(Self, Value)> {
        let Value::Object(mut fields) = preview else {
            return None;
        };
        let value = fields.get(field)?.clone();
        let token = sc_store::sha256_hex(value.to_text().as_bytes());
        fields.insert("review".to_owned(), Value::Text(token.clone()));
        Some((
            Self { token, value },
            edition_for_display(Value::Object(fields)),
        ))
    }

    fn value_for(&self, token: &str) -> Option<&Value> {
        (self.token == token).then_some(&self.value)
    }
}

/// Presents a saved edition using decimal text for whole numbers so a browser can display them exactly.
///
/// The result is a read-only presentation. The checked profile itself is the canonical edition.
#[must_use]
pub fn edition_for_display(edition: Value) -> Value {
    fn numbers_as_text(value: Value) -> Value {
        match value {
            Value::Int(number) => Value::Text(number.to_string()),
            Value::List(items) => Value::List(items.into_iter().map(numbers_as_text).collect()),
            Value::Object(fields) => Value::Object(
                fields
                    .into_iter()
                    .map(|(key, value)| (key, numbers_as_text(value)))
                    .collect(),
            ),
            other => other,
        }
    }

    numbers_as_text(edition)
}

/// Presents a checked saved edition and the explanations for its current rules.
#[must_use]
pub fn saved_edition_for_display(profile: &Profile) -> Value {
    let mut display = edition_for_display(profile.to_value());
    if let Value::Object(fields) = &mut display {
        fields.insert("rule_explanations".to_owned(), rule_explanations(profile));
    }
    display
}

pub(crate) fn rule_explanations(profile: &Profile) -> Value {
    Value::Object(
        profile
            .rules
            .iter()
            .filter_map(|rule| {
                profile
                    .explain_rule(&rule.id)
                    .map(|text| (rule.id.clone(), Value::Text(text)))
            })
            .collect(),
    )
}
