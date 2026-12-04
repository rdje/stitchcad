use crate::ProjectError;
use sc_store::{parse, Value};
use sc_viewer::shell::Shell;
use std::io::{self, Read, Write};
use std::process::{Command, Stdio};

pub(super) const WORKER_ARG: &str = "--production-check-worker";

fn worker_error(message: impl Into<String>) -> ProjectError {
    ProjectError::new("production_check_worker", message)
}

pub(super) fn check(input: &str) -> Result<Value, String> {
    let Value::Object(mut fields) = parse(input).map_err(|error| error.to_string())? else {
        return Err("The production check needs a project and writer settings.".to_owned());
    };
    let Some(Value::Text(image)) = fields.remove("project") else {
        return Err("The production check needs a project image.".to_owned());
    };
    let request = fields
        .remove("request")
        .ok_or("The production check needs writer settings.")?;
    let mut shell = Shell::open_project(&image, (640, 480))?;
    shell.check_profile_production(request)
}

pub(super) fn run_stdio() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input)?;
    let output = check(&input).map_err(io::Error::other)?;
    io::stdout().lock().write_all(output.to_text().as_bytes())
}

pub(super) fn report(output: Value) -> Result<Value, ProjectError> {
    let Value::Object(mut response) = output else {
        return Err(worker_error(
            "The production check returned an unreadable report.",
        ));
    };
    if let Some(report) = response.remove("report") {
        return Ok(report);
    }
    let diagnostic = response
        .get("diagnostic")
        .and_then(Value::as_object)
        .ok_or_else(|| worker_error("The production check returned no report."))?;
    let text = |name| diagnostic.get(name).and_then(Value::as_text);
    Err(ProjectError {
        code: text("failed").unwrap_or("production_check").to_owned(),
        message: text("message")
            .unwrap_or("The production check was refused.")
            .to_owned(),
        field: text("field").map(str::to_owned),
    })
}

pub(super) fn run_worker(input: &str) -> Result<String, ProjectError> {
    let executable = std::env::current_exe().map_err(|error| worker_error(error.to_string()))?;
    let mut command = Command::new(executable);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command
        .arg(WORKER_ARG)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| worker_error(error.to_string()))?;
    let sent = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("The production check worker has no input pipe."))
        .and_then(|mut pipe| pipe.write_all(input.as_bytes()));
    let output = child
        .wait_with_output()
        .map_err(|error| worker_error(error.to_string()))?;
    sent.map_err(|error| worker_error(error.to_string()))?;
    if !output.status.success() {
        return Err(worker_error(
            "The production check worker stopped unexpectedly.",
        ));
    }
    let text =
        std::str::from_utf8(&output.stdout).map_err(|error| worker_error(error.to_string()))?;
    let value = parse(text).map_err(|error| worker_error(error.to_string()))?;
    Ok(report(value)?.to_text())
}
