//! Replay the authored agent sessions, check their frozen output digests and judge the passing designs.
#![allow(clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
use sc_artifacts::{
    compare, from_canonical_text, judge_pattern, to_canonical_text, Comparison, Expectations,
};
use sc_cli::replay;
use sc_store::{parse, sha256_hex, FilePath, MemoryRepository, Repository};

const DECLARED: &str = include_str!("../../../conformance/reference-skirt/expectations.json");
const REFERENCE_SESSION: &str = include_str!("../../../conformance/reference-skirt/session.json");
const REFERENCE_SHA256: &str = "9bb1de1f03dbcb120786580c246f6277a47186d2424716d014153e3d90bb6f4e";
// T2 of the units chapter: 10 micrometres for internal geometry, the class of a re-flattened curve. It applies to every line the book pins, which is every line.
const TOLERANCE: i64 = 10;

struct ReplayFixture {
    name: &'static str,
    session: &'static str,
    prompt: &'static str,
    canonical_sha256: &'static str,
}

const PASSING: [ReplayFixture; 2] = [
    ReplayFixture {
        name: "haiku-1",
        session: include_str!("../../../conformance/agent-gate/haiku-1/session.json"),
        prompt: include_str!("../../../conformance/agent-gate/haiku-1/prompt.txt"),
        canonical_sha256: "5f8ab0abe87a621fb30be4d2275b274a788dcd7f8aa9770815b2e7c49a1dff5e",
    },
    ReplayFixture {
        name: "sonnet-1",
        session: include_str!("../../../conformance/agent-gate/sonnet-1/session.json"),
        prompt: include_str!("../../../conformance/agent-gate/sonnet-1/prompt.txt"),
        canonical_sha256: "f1a442b76b33f62b6c59816fd8179e95f12be569efb14fafb8ed1925ca8a7b04",
    },
];

const FIRST_READING: ReplayFixture = ReplayFixture {
    name: "first-reading",
    session: include_str!("../../../conformance/agent-gate-history/first-reading/session.json"),
    prompt: include_str!("../../../conformance/agent-gate-history/first-reading/prompt.txt"),
    canonical_sha256: "b99f5a1c47d011dfb668908e17f09293360d47d9d21ad611d6bf6d38ecd8ab0b",
};

#[test]
fn the_fixtures_keep_distinct_sessions_and_their_prompts() {
    let mut sessions = Vec::new();
    for run in PASSING.into_iter().chain([FIRST_READING]) {
        assert!(!run.prompt.trim().is_empty(), "{}", run.name);
        assert!(!sessions.contains(&run.session), "{}", run.name);
        sessions.push(run.session);
    }
}

// What the command-line path writes, given only what the agent recorded.
fn replayed(run: &ReplayFixture) -> String {
    let session = parse(run.session).expect("a session");
    let mut disk = MemoryRepository::new();
    replay(&session, &mut disk).unwrap_or_else(|failure| panic!("{}: {failure:?}", run.name));
    let bytes = disk
        .read(&FilePath::new("exports/agent.json").expect("a path"))
        .expect("reads")
        .unwrap_or_else(|| panic!("{}: the session wrote no exports/agent.json", run.name));
    String::from_utf8(bytes).expect("text")
}

#[test]
fn the_command_line_replays_each_session_to_its_frozen_digest() {
    for run in PASSING.into_iter().chain([FIRST_READING]) {
        assert_eq!(
            sha256_hex(replayed(&run).as_bytes()),
            run.canonical_sha256,
            "{}",
            run.name
        );
    }
}

#[test]
fn each_session_drew_what_the_fixture_declares() {
    let expected = Expectations::from_text(DECLARED).expect("a declaration");
    let mut wrong = Vec::new();
    for run in PASSING {
        let pattern = from_canonical_text(&replayed(&run)).expect("reads");
        for finding in judge_pattern(&pattern, &expected) {
            wrong.push(format!(
                "{}: {}: {}",
                run.name, finding.code, finding.detail
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn each_session_golden_matches_within_the_declared_tolerance() {
    let mut disk = MemoryRepository::new();
    replay(
        &parse(REFERENCE_SESSION).expect("reference session"),
        &mut disk,
    )
    .expect("replays reference");
    let reference = disk
        .read(&FilePath::new("exports/reference-skirt.canonical.json").expect("a path"))
        .expect("reads reference")
        .expect("the reference export");
    assert_eq!(sha256_hex(&reference), REFERENCE_SHA256);
    let reference = String::from_utf8(reference).expect("reference text");
    let mut wrong = Vec::new();
    for run in PASSING {
        // A label's place and punctuation are free, and its words are the judge's above, so the comparison is of everything else.
        let without_labels = |text: &str| {
            let mut pattern = from_canonical_text(text).expect("reads");
            for piece in &mut pattern.pieces {
                piece.labels.clear();
                // Added at G3, after these sessions. A dart's legs are still compared as lines, which the sessions drew.
                piece.closures.clear();
            }
            pattern.style = String::new();
            // Added at G3 too. The judge above walks the fixture's own table of seams over these lines.
            pattern.seams.clear();
            to_canonical_text(&pattern)
        };
        match compare(
            &without_labels(&reference),
            &without_labels(&replayed(&run)),
            TOLERANCE,
        )
        .expect("both read")
        {
            Comparison::Identical
            | Comparison::FormattingOnly
            | Comparison::WithinTolerance { .. } => {}
            Comparison::Different(found) => {
                let listed: Vec<String> = found
                    .iter()
                    .map(|item| format!("{} {}", item.piece, item.field))
                    .collect();
                wrong.push(format!("{}: {}", run.name, listed.join(", ")));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
