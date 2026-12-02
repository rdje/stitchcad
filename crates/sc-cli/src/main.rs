//! The `stitchcad` command.
use sc_cli::{replay, Failure};
use sc_profiles::{verify_profile_share_packet, Refusal, MAX_PROFILE_SHARE_PACKET_BYTES};
use sc_store::{parse, DirectoryRepository};
use std::io::Read;
use std::process::ExitCode;

mod profile_interview;

const USAGE: &str = "usage: stitchcad replay <session.json> <project-directory>\n       stitchcad profile <project-directory>\n       stitchcad verify-profile-share <packet.json> <sha256>";

fn run(arguments: &[String]) -> Result<String, Failure> {
    let [command, file, target] = arguments else {
        return Err(Failure::usage(USAGE));
    };
    match command.as_str() {
        "replay" => replay_file(file, target),
        "verify-profile-share" => verify_review_file(file, target),
        _ => Err(Failure::usage(USAGE)),
    }
}

fn replay_file(session: &str, project: &str) -> Result<String, Failure> {
    let text = std::fs::read_to_string(session)
        .map_err(|error| Failure::usage(&format!("{session}: {error}")))?;
    let session_value =
        parse(&text).map_err(|error| Failure::usage(&format!("{session}: {error}")))?;
    let repository = DirectoryRepository::new(project)
        .map_err(|error| Failure::usage(&format!("{project}: {error}")))?;
    replay(&session_value, repository).map(|transcript| transcript.to_text())
}

fn verify_review_file(path: &str, expected_digest: &str) -> Result<String, Failure> {
    let unreadable = || {
        Failure::from(&Refusal {
            code: "profile_share_packet_unavailable",
            field: "public_profile".to_owned(),
            message: "open a regular file containing the public review packet".to_owned(),
        })
    };
    if !std::fs::metadata(path).map_err(|_| unreadable())?.is_file() {
        return Err(unreadable());
    }
    let limit = u64::from(MAX_PROFILE_SHARE_PACKET_BYTES) + 1;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(limit).read_to_end(&mut bytes))
        .map_err(|_| unreadable())?;
    verify_profile_share_packet(&bytes, expected_digest)
        .map(|packet| packet.into_value().to_text())
        .map_err(|refusal| Failure::from(&refusal))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let [command, project] = arguments.as_slice() {
        if command == "profile" {
            return profile_interview::run(
                project,
                std::io::stdin().lock(),
                std::io::stdout().lock(),
            );
        }
    }
    match run(&arguments) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(failure) => {
            print!("{}", failure.to_value().to_text());
            ExitCode::FAILURE
        }
    }
}
