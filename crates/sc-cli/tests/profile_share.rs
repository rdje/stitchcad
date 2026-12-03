//! The native reviewer opens only the public packet produced by the session.
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use sc_cli::Running;
use sc_profiles::{verify_profile_share_packet, ProfileShareRole, MAX_PROFILE_SHARE_PACKET_BYTES};
use sc_store::{parse, sha256_hex, DirectoryRepository, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SKIRT: &str = include_str!("../../../conformance/reference-skirt/session.json");

fn review(directory: &Path, digest: &str) -> Output {
    packet_command(directory, "verify-profile-share", digest, &[])
}

fn packet_command(directory: &Path, verb: &str, digest: &str, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_stitchcad"))
        .current_dir(directory)
        .args([verb, "received.json", digest])
        .args(extra)
        .output()
        .expect("reviews the detached packet")
}

fn refusal(output: Output, expected_code: &str) {
    assert!(!output.status.success());
    assert!(output.stderr.is_empty());
    check_refusal(&output.stdout, expected_code);
}

fn approval_refusal(output: Output, expected_code: &str) {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty(), "a refusal must release no bytes");
    check_refusal(&output.stderr, expected_code);
}

fn check_refusal(bytes: &[u8], expected_code: &str) {
    let response = std::str::from_utf8(bytes).expect("refusal text");
    let fields = parse(response).expect("canonical refusal");
    let fields = fields.as_object().expect("refusal object");
    assert_eq!(fields["failed"].as_text(), Some(expected_code));
    assert!(!fields.contains_key("public_profile"));
    assert!(!response.contains("private-"), "{response}");
}

#[test]
fn a_reviewer_checks_the_exact_packet_without_the_private_project() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("profile-share-review");
    let source = root.join("source");
    let reviewer = root.join("reviewer");
    std::fs::create_dir_all(&root).expect("test output root");
    for path in [&source, &reviewer] {
        if path.exists() {
            std::fs::remove_dir_all(path).expect("clears the last run");
        }
    }
    std::fs::create_dir(&reviewer).expect("empty reviewer directory");
    let repository = DirectoryRepository::new(&source).expect("private project directory");
    let mut session =
        Running::open(&parse(SKIRT).expect("opening"), repository).expect("opens session");
    let edition = parse(
        r#"{"do":"stage_profile","profile":{
          "profile_id":"private-cutting-room","schema_version":"2.0","content_version":"1.0.0",
          "system":{"vendor":"private-factory","product":"private-system","version_range":["13.x"]},
          "accepts":["plt","dxf-aama-named"],
          "parameters":[
            {"name":"units","type":"enum","state":"known","value":"mm","domain":["mm","cm"]},
            {"name":"cut_sew_swap","type":"bool","state":"known","value":false}
          ],
          "constraints_ast":[],
          "composition":{"precedence":["hard_restriction","factory_override","preference","default"]}
        }}"#,
    )
    .expect("private profile edition");
    let save = parse(r#"{"do":"save"}"#).expect("save step");
    session.step(&edition).expect("stages private edition");
    session.step(&save).expect("saves private edition");
    let preview = session
        .step(
            &parse(
                r#"{"do":"preview_profile_share","profile_id":"private-cutting-room","content_version":"1.0.0"}"#,
            )
            .expect("preview step"),
        )
        .expect("previews public packet");
    let expected = &preview.as_object().expect("preview transcript")["result"];
    let digest = expected.as_object().expect("preview object")["sha256"]
        .as_text()
        .expect("preview digest");
    let prepare = parse(&format!(
        r#"{{"do":"prepare_profile_share","profile_id":"private-cutting-room","content_version":"1.0.0","sha256":"{digest}"}}"#
    ))
    .expect("prepare step");
    let packet = session.step(&prepare).expect("prepares exact packet");
    let packet = packet.as_object().expect("prepare transcript")["result"]
        .as_text()
        .expect("packet path");
    session.step(&save).expect("saves review packet");
    let received = reviewer.join("received.json");
    std::fs::copy(source.join(packet), &received).expect("hands over just the packet file");

    let output = review(&reviewer, digest);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, expected.to_text().as_bytes());
    let canonical = std::fs::read_to_string(&received).expect("original remains readable");
    assert_eq!(sha256_hex(canonical.as_bytes()), digest);
    assert!(!canonical.contains("private-"));
    assert!(!reviewer.join("project.json").exists());
    assert!(!reviewer.join("profiles").exists());
    check_statements(&reviewer, &canonical, digest);

    refusal(
        review(&reviewer, &"0".repeat(64)),
        "profile_share_digest_mismatch",
    );
    let mut extra = expected.as_object().expect("preview object")["public_profile"].clone();
    let Value::Object(ref mut fields) = extra else {
        unreachable!("public payload object");
    };
    fields.insert(
        "private_customer".to_owned(),
        Value::Text("private-measurements".to_owned()),
    );
    for invalid in [
        extra.to_text(),
        canonical.replace("\"mm\"", "\"private-measurements\""),
        canonical.replace("\"dxf-aama-named\"", "\"plt\""),
        canonical.trim().to_owned(),
        " ".repeat(usize::from(MAX_PROFILE_SHARE_PACKET_BYTES) + 1),
    ] {
        std::fs::write(&received, &invalid).expect("test packet");
        refusal(
            review(&reviewer, &sha256_hex(invalid.as_bytes())),
            "profile_share_packet_invalid",
        );
    }
}

fn check_statements(reviewer: &Path, canonical: &str, digest: &str) {
    let packet = verify_profile_share_packet(canonical.as_bytes(), digest).expect("exact packet");
    for role in ProfileShareRole::ALL {
        let output = packet_command(reviewer, "profile-share-statement", digest, &[role.token()]);
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, packet.approval_statement(role).as_bytes());
    }
    refusal(
        packet_command(
            reviewer,
            "profile-share-statement",
            digest,
            &["private-role"],
        ),
        "profile_share_role_unknown",
    );
    refusal(
        packet_command(
            reviewer,
            "profile-share-statement",
            &"0".repeat(64),
            &["maintainer"],
        ),
        "profile_share_digest_mismatch",
    );
}

fn make_test_signer(root: &Path, role: ProfileShareRole) -> (PathBuf, String) {
    let key = root.join(role.token());
    let status = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(&key)
        .status()
        .expect("OpenSSH is available");
    assert!(status.success());
    let public = std::fs::read_to_string(key.with_extension("pub")).expect("test public key");
    (key, public)
}

fn sign_statement(key: &Path, statement: &[u8]) -> Vec<u8> {
    let mut child = Command::new("ssh-keygen")
        .args(["-Y", "sign", "-n", "stitchcad-profile-share", "-f"])
        .arg(key)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("OpenSSH can sign");
    child
        .stdin
        .take()
        .expect("signer input")
        .write_all(statement)
        .expect("writes the exact statement");
    let output = child.wait_with_output().expect("signs");
    assert!(output.status.success());
    output.stdout
}

#[test]
#[ignore = "requires OpenSSH with ssh-keygen -Y support"]
fn the_native_reviewer_requires_three_trusted_signatures_before_releasing_bytes() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("signed-profile-share");
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("clears the last test");
    }
    let signer_root = root.join("synthetic-signers");
    let received = root.join("received");
    std::fs::create_dir_all(&signer_root).expect("test signer directory");
    std::fs::create_dir(&received).expect("received review directory");
    let packet = parse(
        r#"{"format":"public-factory-profile-1","accepts":["dxf-aama-named"],"parameters":{"units":"mm"}}"#,
    )
    .expect("test public packet")
    .to_text();
    let digest = sha256_hex(packet.as_bytes());
    std::fs::write(received.join("received.json"), &packet).expect("received packet");
    let people = ["test-contributor", "test-sewist", "test-maintainer"];
    let signers = ProfileShareRole::ALL.map(|role| make_test_signer(&signer_root, role));
    let mut policy = String::new();
    for (index, role) in ProfileShareRole::ALL.into_iter().enumerate() {
        let (key, public) = &signers[index];
        let person = people[index];
        policy.push_str(&format!("{}:{person} {public}", role.token()));
        let output = packet_command(
            &received,
            "profile-share-statement",
            &digest,
            &[role.token()],
        );
        assert!(output.status.success(), "{output:?}");
        let signature = sign_statement(key, &output.stdout);
        std::fs::write(
            received.join(format!("{}.json.sig", role.token())),
            signature,
        )
        .expect("received signature");
    }
    let policy_path = root.join("trusted-signers");
    std::fs::write(&policy_path, &policy).expect("operator's trusted policy");
    let check = |verb: &str, digest: &str| {
        packet_command(
            &received,
            verb,
            digest,
            &[policy_path.to_str().expect("policy path"), "."],
        )
    };
    let verify = |digest| check("verify-profile-share-approvals", digest);
    let handoff = |digest| check("verify-profile-share-consent", digest);
    let contributor_only = policy.lines().next().expect("contributor policy row");
    std::fs::write(&policy_path, contributor_only).expect("only contributor authority");
    let output = handoff(&digest);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, packet.as_bytes());
    approval_refusal(verify(&digest), "profile_share_approval_missing");

    let contributor = received.join("contributor.json.sig");
    let consent = std::fs::read(&contributor).expect("contributor signature");
    std::fs::remove_file(&contributor).expect("consent has not been supplied");
    approval_refusal(handoff(&digest), "profile_share_approval_missing");
    std::fs::copy(received.join("domain-expert.json.sig"), &contributor).expect("wrong signature");
    approval_refusal(handoff(&digest), "profile_share_approval_missing");
    std::fs::write(&contributor, consent).expect("restores consent");
    std::fs::write(&policy_path, &policy).expect("restores all roles");

    let output = verify(&digest);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, packet.as_bytes());

    let maintainer = received.join("maintainer.json.sig");
    let original = std::fs::read(&maintainer).expect("maintainer signature");
    std::fs::remove_file(&maintainer).expect("signature is missing");
    approval_refusal(verify(&digest), "profile_share_approval_missing");
    std::fs::copy(received.join("domain-expert.json.sig"), &maintainer).expect("wrong signature");
    approval_refusal(verify(&digest), "profile_share_approval_missing");
    let output = packet_command(
        &received,
        "profile-share-statement",
        &digest,
        &["maintainer"],
    );
    assert!(output.status.success());
    std::fs::write(&maintainer, sign_statement(&signers[0].0, &output.stdout))
        .expect("the wrong key signed the correct statement");
    approval_refusal(verify(&digest), "profile_share_approval_missing");
    std::fs::write(&maintainer, original).expect("restores the original signature");

    let without_maintainer = policy
        .lines()
        .filter(|line| !line.starts_with("maintainer:"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&policy_path, without_maintainer).expect("maintainer key was removed");
    approval_refusal(verify(&digest), "profile_share_approval_missing");
    let alternate = policy.replace(&signers[2].1, &signers[1].1);
    std::fs::write(&policy_path, alternate).expect("one key is registered for both reviewers");
    approval_refusal(verify(&digest), "profile_share_reviewers_not_distinct");
    let alternate = policy.replace(people[2], people[1]);
    std::fs::write(&policy_path, alternate).expect("one person is named for both reviewers");
    approval_refusal(verify(&digest), "profile_share_reviewers_not_distinct");
    std::fs::write(&policy_path, policy).expect("restores trusted policy");

    let changed = packet.replace("\"mm\"", "\"cm\"");
    std::fs::write(received.join("received.json"), &changed).expect("changed contribution");
    approval_refusal(
        verify(&sha256_hex(changed.as_bytes())),
        "profile_share_approval_missing",
    );
    approval_refusal(
        handoff(&sha256_hex(changed.as_bytes())),
        "profile_share_approval_missing",
    );
    std::fs::remove_dir_all(&signer_root).expect("removes ephemeral private test keys");
}
