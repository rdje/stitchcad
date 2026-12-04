//! Shared questions for the guided Factory Profile setup.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use sc_constraints::Value as Operand;
use sc_profiles::{Kind, ParamValue};
use sc_store::Value;
use std::collections::BTreeMap;

const MESSAGES: &str = include_str!("../locales/en/profile.ftl");

/// An explicit setup choice, before it becomes a profile parameter.
#[derive(Clone, Copy, Debug)]
pub enum Answer {
    /// A named choice in the profile's registered vocabulary.
    Symbol(&'static str),
    /// A yes-or-no choice.
    Bool(bool),
}

impl Answer {
    /// The authored value of the parameter or its declared domain member.
    #[must_use]
    pub fn parameter(self) -> ParamValue {
        match self {
            Self::Symbol(token) => ParamValue::Symbol(token.to_owned()),
            Self::Bool(value) => ParamValue::Bool(value),
        }
    }

    /// The value in the condition of a rule derived from this answer.
    #[must_use]
    pub fn operand(self) -> Operand {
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
    /// The type of that parameter.
    pub kind: Kind,
    /// The message key for the question.
    pub prompt: &'static str,
    /// The message key for the field's short label.
    pub label: &'static str,
    /// The stable ID of the rule made from a known answer.
    pub rule: &'static str,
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

/// Describes the four questions and choices without opening a project.
#[must_use]
pub fn describe() -> Option<Value> {
    let messages = messages()?;
    let localized = |key| render(&messages, key, None).map(Value::Text);
    let mut questions = Vec::new();
    for question in QUESTIONS {
        let choice = |key, value| {
            Some(Value::Object(BTreeMap::from([
                ("label".to_owned(), localized(key)?),
                ("value".to_owned(), value),
            ])))
        };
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
        ("questions".to_owned(), Value::List(questions)),
    ])))
}
