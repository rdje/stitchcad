use crate::ProjectError;
use sc_store::{parse, Value};
use sc_viewer::shell::Shell;
use std::io::{self, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub(super) const WORKER_ARG: &str = "--production-check-worker";

fn worker_error(message: impl Into<String>) -> ProjectError {
    ProjectError::new("production_check_worker", message)
}

fn canceled() -> ProjectError {
    ProjectError::new("production_check_canceled", "Production check canceled.")
}

#[derive(Default)]
pub(super) struct Checks {
    slot: Mutex<CheckSlot>,
}

#[derive(Default)]
struct CheckSlot {
    last_id: u64,
    active: Option<Arc<CheckJob>>,
}

pub(super) struct ActiveCheck<'a> {
    checks: &'a Checks,
    job: Arc<CheckJob>,
}

pub(super) struct CheckJob {
    id: String,
    process: Mutex<CheckProcess>,
}

#[derive(Default)]
struct CheckProcess {
    canceled: bool,
    child: Option<Child>,
}

impl Checks {
    pub(super) fn begin(&self) -> Result<ActiveCheck<'_>, ProjectError> {
        let mut slot = self
            .slot
            .lock()
            .map_err(|error| worker_error(error.to_string()))?;
        if slot.active.is_some() {
            return Err(worker_error("A production check is already running."));
        }
        slot.last_id = slot
            .last_id
            .checked_add(1)
            .ok_or_else(|| worker_error("Reopen StitchCAD to start another production check."))?;
        let job = Arc::new(CheckJob {
            id: slot.last_id.to_string(),
            process: Mutex::default(),
        });
        slot.active = Some(Arc::clone(&job));
        Ok(ActiveCheck { checks: self, job })
    }

    pub(super) fn cancel(&self, id: &str) -> Result<(), ProjectError> {
        let job = self
            .slot
            .lock()
            .map_err(|error| worker_error(error.to_string()))?
            .active
            .as_ref()
            .filter(|job| job.id == id)
            .cloned();
        if let Some(job) = job {
            job.cancel()?;
        }
        Ok(())
    }
}

impl ActiveCheck<'_> {
    pub(super) fn id(&self) -> &str {
        &self.job.id
    }

    pub(super) fn worker(&self) -> Arc<CheckJob> {
        Arc::clone(&self.job)
    }
}

impl Drop for ActiveCheck<'_> {
    fn drop(&mut self) {
        let _ = self.job.cancel();
        let mut slot = self
            .checks
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        slot.active = None;
    }
}

impl CheckJob {
    fn lock(&self) -> Result<MutexGuard<'_, CheckProcess>, ProjectError> {
        self.process
            .lock()
            .map_err(|error| worker_error(error.to_string()))
    }

    fn cancel(&self) -> Result<(), ProjectError> {
        let mut process = self.lock()?;
        if let Some(child) = process.child.as_mut() {
            if let Err(error) = child.kill() {
                if child
                    .try_wait()
                    .map_err(|failure| worker_error(failure.to_string()))?
                    .is_none()
                {
                    return Err(worker_error(error.to_string()));
                }
            }
        }
        process.canceled = true;
        Ok(())
    }

    fn start(&self, command: &mut Command) -> Result<(ChildStdin, ChildStdout), ProjectError> {
        let mut process = self.lock()?;
        if process.canceled {
            return Err(canceled());
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| worker_error(error.to_string()))?;
        let pipes = child.stdin.take().zip(child.stdout.take());
        process.child = Some(child);
        pipes.ok_or_else(|| worker_error("The production check worker has no pipes."))
    }

    fn finish(&self) -> Result<(), ProjectError> {
        let mut process = self.lock()?;
        let status = process
            .child
            .as_mut()
            .ok_or_else(|| worker_error("The production check worker was unavailable."))?
            .wait()
            .map_err(|error| worker_error(error.to_string()))?;
        process.child = None;
        if process.canceled {
            return Err(canceled());
        }
        if !status.success() {
            return Err(worker_error(
                "The production check worker stopped unexpectedly.",
            ));
        }
        Ok(())
    }

    pub(super) fn run(&self, input: &str) -> Result<String, ProjectError> {
        let executable =
            std::env::current_exe().map_err(|error| worker_error(error.to_string()))?;
        let mut command = Command::new(executable);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let (mut stdin, mut stdout) = self.start(command.arg(WORKER_ARG))?;
        let sent = stdin.write_all(input.as_bytes());
        drop(stdin);
        let mut output = String::new();
        let received = stdout.read_to_string(&mut output);
        drop(stdout);
        self.finish()?;
        sent.and(received)
            .map_err(|error| worker_error(error.to_string()))?;
        let value = parse(&output).map_err(|error| worker_error(error.to_string()))?;
        Ok(report(value)?.to_text())
    }
}

impl Drop for CheckJob {
    fn drop(&mut self) {
        let process = self
            .process
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(mut child) = process.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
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
    let preview_manifest = match fields.remove("preview_manifest") {
        Some(Value::Bool(preview)) => preview,
        None => false,
        Some(_) => return Err("Choose whether to preview the production manifest.".to_owned()),
    };
    let mut shell = Shell::open_project(&image, (640, 480))?;
    if preview_manifest {
        shell.preview_production_manifest(request)
    } else {
        shell.check_profile_production(request)
    }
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

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::*;
    use std::io::{BufRead, BufReader};

    #[test]
    fn canceling_a_check_reaps_its_worker_and_leaves_the_next_check_available() {
        const CHILD_MODE: &str = "STITCHCAD_PRODUCTION_CANCEL_CHILD";
        const READY: &str = "Waiting in the production check worker";
        if std::env::var_os(CHILD_MODE).is_some() {
            println!("{READY}");
            io::stdout().flush().expect("announce startup");
            io::copy(&mut io::stdin().lock(), &mut io::sink()).expect("wait for the parent pipe");
            return;
        }

        let checks = Checks::default();
        let mut command = Command::new(std::env::current_exe().expect("test worker executable"));
        command.args([
            "--exact",
            "production_check::tests::canceling_a_check_reaps_its_worker_and_leaves_the_next_check_available",
            "--nocapture",
        ]).env(CHILD_MODE, "1");

        let active = checks.begin().expect("reserve the first check");
        let old_id = active.id().to_owned();
        let (input, output) = active
            .job
            .start(&mut command)
            .expect("start the first worker");
        assert!(BufReader::new(output)
            .lines()
            .map_while(Result::ok)
            .any(|line| line.contains(READY)));
        assert!(checks.begin().is_err(), "only one check can run at a time");
        checks.cancel(&old_id).expect("cancel the running worker");
        assert_eq!(
            active.job.finish().expect_err("worker canceled").code,
            "production_check_canceled"
        );
        assert!(active.job.lock().expect("worker state").child.is_none());
        drop(input);
        drop(active);

        let active = checks.begin().expect("reserve the next check");
        checks.cancel(&old_id).expect("ignore stale cancellation");
        let (input, mut output) = active
            .job
            .start(&mut command)
            .expect("start the next worker");
        drop(input);
        let mut transcript = String::new();
        output
            .read_to_string(&mut transcript)
            .expect("read the completed check");
        assert!(transcript.contains(READY));
        active.job.finish().expect("the next worker completed");
        drop(active);

        let active = checks
            .begin()
            .expect("reserve a check before preparing its copy");
        checks
            .cancel(active.id())
            .expect("cancel before worker start");
        assert_eq!(
            active
                .job
                .start(&mut command)
                .expect_err("no worker started")
                .code,
            "production_check_canceled"
        );
    }
}
