//! The guided terminal entry point for a Factory Profile.
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use sc_cli::{saved_session_opening, Failure, Running};
use sc_constraints::{Expr, Rule, Scope, TemplatePart, Value as Operand};
use sc_profiles::{
    ContentVersion, Effect, Kind, ParamValue, Parameter, Profile, Resolve, State, TargetSystem,
};
use sc_store::{DirectoryRepository, Value};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

const MESSAGES: &str = include_str!("../locales/en/profile.ftl");

enum End {
    Cancelled,
    Refused(&'static str),
    Io,
}

impl From<io::Error> for End {
    fn from(_: io::Error) -> Self {
        Self::Io
    }
}

#[derive(Clone, Copy)]
enum Answer {
    Symbol(&'static str),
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
}

struct Question {
    field: &'static str,
    kind: Kind,
    prompt: &'static str,
    label: &'static str,
    rule: &'static str,
    options: &'static [(&'static str, Answer)],
}

const QUESTIONS: [Question; 4] = [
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

struct Interview<I, O> {
    input: I,
    output: O,
    messages: FluentBundle<FluentResource>,
}

impl<I: BufRead, O: Write> Interview<I, O> {
    fn new(input: I, output: O) -> Option<Self> {
        let resource = FluentResource::try_new(MESSAGES.to_owned()).ok()?;
        let mut messages = FluentBundle::new(vec!["en".parse().ok()?]);
        messages.add_resource(resource).ok()?;
        messages.set_use_isolating(false);
        Some(Self {
            input,
            output,
            messages,
        })
    }

    fn render(&self, id: &str, arguments: Option<&FluentArgs<'_>>) -> Result<String, End> {
        let pattern = self
            .messages
            .get_message(id)
            .and_then(|message| message.value())
            .ok_or(End::Io)?;
        let mut problems = Vec::new();
        let message = self
            .messages
            .format_pattern(pattern, arguments, &mut problems);
        if !problems.is_empty() {
            return Err(End::Io);
        }
        Ok(message.into_owned())
    }

    fn say(&mut self, id: &str, arguments: Option<&FluentArgs<'_>>) -> Result<(), End> {
        let message = self.render(id, arguments)?;
        writeln!(self.output, "{message}")?;
        self.output.flush()?;
        Ok(())
    }

    fn answer(&mut self) -> Result<String, End> {
        let mut line = String::new();
        self.input.read_line(&mut line)?;
        let answer = line.trim();
        if answer.is_empty() {
            return Err(End::Cancelled);
        }
        Ok(answer.to_owned())
    }

    fn ask<T>(
        &mut self,
        prompt: &str,
        invalid: &str,
        parse: impl Fn(&str) -> Option<T>,
    ) -> Result<T, End> {
        loop {
            self.say(prompt, None)?;
            if let Some(value) = parse(&self.answer()?) {
                return Ok(value);
            }
            self.say(invalid, None)?;
        }
    }

    fn choose(&mut self, prompt: &str, options: &[&str]) -> Result<usize, End> {
        loop {
            self.say(prompt, None)?;
            for (index, label) in options.iter().enumerate() {
                let mut arguments = FluentArgs::new();
                arguments.set("number", index + 1);
                arguments.set("label", self.render(label, None)?);
                self.say("profile_option", Some(&arguments))?;
            }
            let choice = self.answer()?;
            if let Some(index) = choice
                .parse::<usize>()
                .ok()
                .and_then(|number| number.checked_sub(1))
            {
                if index < options.len() {
                    return Ok(index);
                }
            }
            self.say("profile_pick_invalid", None)?;
        }
    }

    fn ask_profile(&mut self) -> Result<Profile, End> {
        self.say("profile_intro", None)?;
        let profile_id = self.ask("profile_name", "profile_name_invalid", profile_name)?;
        let content_version = self.ask("profile_edition", "profile_edition_invalid", edition)?;
        let vendor = self.ask("profile_vendor", "profile_text_invalid", printable)?;
        let product = self.ask("profile_product", "profile_text_invalid", printable)?;
        let version = self.ask(
            "profile_receiver_edition",
            "profile_receiver_edition_invalid",
            receiver_edition,
        )?;
        let mut parameters = Vec::new();
        let mut rules = Vec::new();
        let mut review = Vec::new();
        for question in QUESTIONS {
            let options: Vec<_> = question
                .options
                .iter()
                .map(|(label, _)| *label)
                .chain(["profile_unknown"])
                .collect();
            let selected = self.choose(question.prompt, &options)?;
            let answer = question.options.get(selected).map(|(_, answer)| *answer);
            let mut labels = FluentArgs::new();
            labels.set("field", self.render(question.label, None)?);
            labels.set(
                "answer",
                self.render(options.get(selected).ok_or(End::Io)?, None)?,
            );
            if let Some(answer) = answer {
                let template = self.render("profile_rule", Some(&labels))?;
                let mut rule = Rule::hard(
                    question.rule,
                    vec![TemplatePart::Text(template)],
                    Expr::Is(question.field.to_owned(), answer.operand()),
                );
                rule.scope = Scope::Artifact(sc_artifacts::TARGET.to_owned());
                rule.provenance
                    .push(self.render("profile_rule_source", None)?);
                rules.push(rule);
            }
            review.push(labels);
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
        let mut receiver = FluentArgs::new();
        receiver.set("vendor", vendor.as_str());
        receiver.set("product", product.as_str());
        receiver.set("version", version.as_str());
        self.say("profile_review", Some(&receiver))?;
        for labels in &review {
            self.say("profile_review_line", Some(labels))?;
        }
        if self.choose(
            "profile_confirm",
            &["profile_confirm_yes", "profile_confirm_no"],
        )? != 0
        {
            return Err(End::Cancelled);
        }
        Ok(Profile {
            profile_id,
            content_version,
            system: TargetSystem {
                vendor,
                product,
                version_range: vec![version],
            },
            accepts: vec![sc_artifacts::TARGET.to_owned()],
            parameters,
            logical_bindings: BTreeMap::new(),
            rules,
        })
    }
}

fn profile_name(text: &str) -> Option<String> {
    let mut bytes = text.bytes();
    let starts_with_letter = bytes.next().is_some_and(|byte| byte.is_ascii_lowercase());
    (starts_with_letter
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'))
    .then(|| text.to_owned())
}

fn edition(text: &str) -> Option<ContentVersion> {
    let mut parts = text.split('.').map(|part| {
        let canonical = !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part.len() == 1 || !part.starts_with('0'));
        canonical.then(|| part.parse::<u32>().ok()).flatten()
    });
    let version = ContentVersion(parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

fn printable(text: &str) -> Option<String> {
    text.chars()
        .all(|character| !character.is_control())
        .then(|| text.to_owned())
}

fn receiver_edition(text: &str) -> Option<String> {
    let core = text.strip_suffix(".x").unwrap_or(text);
    core.split('.')
        .all(|part| {
            !part.is_empty() && part != "x" && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
        .then(|| text.to_owned())
}

fn command(verb: &str) -> Value {
    Value::Object(BTreeMap::from([(
        "do".to_owned(),
        Value::Text(verb.to_owned()),
    )]))
}

fn save_failure(failure: Failure) -> End {
    End::Refused(match failure.code() {
        "profile_change_without_version" | "profile_version_without_change" => {
            "profile_version_conflict"
        }
        "stale_project" => "stale_project",
        _ => "profile_cannot_save",
    })
}

fn interview(project: &str, ui: &mut Interview<impl BufRead, impl Write>) -> Result<(), End> {
    let unavailable = |_| End::Refused("profile_project_unavailable");
    if !std::path::Path::new(project).is_dir() {
        return Err(End::Refused("profile_project_unavailable"));
    }
    let mut repository = DirectoryRepository::new(project)
        .map_err(|_| End::Refused("profile_project_unavailable"))?;
    let opening = saved_session_opening(&mut repository).map_err(unavailable)?;
    let mut running = Running::open(&Value::Object(opening), repository).map_err(unavailable)?;
    running.step(&command("reopen")).map_err(unavailable)?;

    let profile = ui.ask_profile()?;
    let stage = Value::Object(BTreeMap::from([
        ("do".to_owned(), Value::Text("stage_profile".to_owned())),
        ("profile".to_owned(), profile.to_value()),
    ]));
    let receipt = running.step(&stage).map_err(save_failure)?;
    running.step(&command("save")).map_err(save_failure)?;
    let path = receipt
        .as_object()
        .and_then(|record| record.get("result"))
        .and_then(Value::as_text)
        .ok_or(End::Io)?;
    let mut arguments = FluentArgs::new();
    arguments.set("path", path);
    ui.say("profile_saved", Some(&arguments))
}

pub(super) fn run(project: &str, input: impl BufRead, output: impl Write) -> ExitCode {
    let Some(mut ui) = Interview::new(input, output) else {
        return ExitCode::FAILURE;
    };
    match interview(project, &mut ui) {
        Ok(()) => ExitCode::SUCCESS,
        Err(End::Cancelled) => {
            if ui.say("profile_cancelled", None).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            let id = match error {
                End::Refused(id) => id,
                _ => "profile_io_failed",
            };
            let _ = ui.say(id, None);
            ExitCode::FAILURE
        }
    }
}
