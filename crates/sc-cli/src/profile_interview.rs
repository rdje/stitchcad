//! The guided terminal entry point for a Factory Profile.
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use sc_cli::{profile_setup, saved_session_opening, Failure, Running};
use sc_profiles::{Profile, TargetSystem};
use sc_store::{DirectoryRepository, Value};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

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

struct Interview<I, O> {
    input: I,
    output: O,
    messages: FluentBundle<FluentResource>,
}

impl<I: BufRead, O: Write> Interview<I, O> {
    fn new(input: I, output: O) -> Option<Self> {
        Some(Self {
            input,
            output,
            messages: profile_setup::messages()?,
        })
    }

    fn render(&self, id: &str, arguments: Option<&FluentArgs<'_>>) -> Result<String, End> {
        profile_setup::render(&self.messages, id, arguments).ok_or(End::Io)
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
        let profile_id = self.ask(
            "profile_name",
            "profile_name_invalid",
            profile_setup::profile_name,
        )?;
        let content_version = self.ask(
            "profile_edition",
            "profile_edition_invalid",
            profile_setup::edition,
        )?;
        let vendor = self.ask(
            "profile_vendor",
            "profile_text_invalid",
            profile_setup::printable,
        )?;
        let product = self.ask(
            "profile_product",
            "profile_text_invalid",
            profile_setup::printable,
        )?;
        let version = self.ask(
            "profile_receiver_edition",
            "profile_receiver_edition_invalid",
            profile_setup::receiver_edition,
        )?;
        let mut answers = [None; profile_setup::QUESTIONS.len()];
        let mut review = Vec::new();
        for (question, answer) in profile_setup::QUESTIONS.into_iter().zip(&mut answers) {
            let options: Vec<_> = question
                .options
                .iter()
                .map(|(label, _)| *label)
                .chain(["profile_unknown"])
                .collect();
            let selected = self.choose(question.prompt, &options)?;
            *answer = question.options.get(selected).map(|(_, answer)| *answer);
            let mut labels = FluentArgs::new();
            labels.set("field", self.render(question.label, None)?);
            labels.set(
                "answer",
                self.render(options.get(selected).ok_or(End::Io)?, None)?,
            );
            review.push(labels);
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
        profile_setup::Setup {
            profile_id,
            content_version,
            system: TargetSystem {
                vendor,
                product,
                version_range: vec![version],
            },
            answers,
        }
        .build(&self.messages)
        .ok_or(End::Io)
    }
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
