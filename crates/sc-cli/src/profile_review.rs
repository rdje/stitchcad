//! Native signature verification for a separately trusted public-profile review policy.
use sc_cli::Failure;
use sc_profiles::{
    authorize_profile_share, authorize_profile_share_handoff, ProfileShareAuthority,
    ProfileSharePreview, ProfileShareRole, ProfileShareSigner, Refusal,
};
use std::cell::Cell;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

const NAMESPACE: &str = "stitchcad-profile-share";
const POLICY_LIMIT: u16 = 4096;
const SIGNATURE_LIMIT: u64 = 4096;

pub(super) fn read_regular_file(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a file",
        ));
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}

struct Signer<'a> {
    role: ProfileShareRole,
    account: &'a str,
    person: &'a str,
    key: &'a str,
}

fn policy_signers(policy: &str) -> Option<Vec<Signer<'_>>> {
    let mut signers: Vec<Signer<'_>> = Vec::new();
    for line in policy.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_ascii_whitespace();
        let account = fields.next()?;
        let (role, person) = account.split_once(':')?;
        let role = ProfileShareRole::from_token(role)?;
        if person.is_empty()
            || !person
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.@".contains(&byte))
            || fields.next()? != "ssh-ed25519"
        {
            return None;
        }
        let key = fields.next()?;
        // The wire encoding of an Ed25519 public key is 51 bytes, with one base64 spelling.
        if key.len() != 68
            || !key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"+/".contains(&byte))
            || signers.iter().any(|signer| signer.role == role)
        {
            return None;
        }
        signers.push(Signer {
            role,
            account,
            person,
            key,
        });
    }
    Some(signers)
}

struct NativeAuthority<'a> {
    signers: Vec<Signer<'a>>,
    policy_path: &'a Path,
    policy_bytes: &'a [u8],
    signature_dir: &'a Path,
    verifier_unavailable: Cell<bool>,
}

impl NativeAuthority<'_> {
    fn policy_unchanged(&self) -> bool {
        read_regular_file(self.policy_path, u64::from(POLICY_LIMIT) + 1)
            .is_ok_and(|bytes| bytes == self.policy_bytes)
    }

    fn verify(&self, signer: &Signer<'_>, signature: &Path, message: &[u8]) -> io::Result<bool> {
        let mut child = Command::new("ssh-keygen")
            .args(["-Y", "verify", "-n", NAMESPACE, "-I", signer.account, "-f"])
            .arg(self.policy_path)
            .arg("-s")
            .arg(signature)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let written = child
            .stdin
            .take()
            .is_some_and(|mut input| input.write_all(message).is_ok());
        let status = child.wait()?;
        Ok(written && status.success())
    }
}

impl ProfileShareAuthority for NativeAuthority<'_> {
    fn authenticated_signer(
        &self,
        role: ProfileShareRole,
        statement: &[u8],
    ) -> Option<ProfileShareSigner<'_>> {
        let signer = self.signers.iter().find(|entry| entry.role == role)?;
        let signature = self
            .signature_dir
            .join(format!("{}.json.sig", role.token()));
        let metadata = std::fs::metadata(&signature).ok()?;
        if !metadata.is_file() || metadata.len() > SIGNATURE_LIMIT || !self.policy_unchanged() {
            return None;
        }
        match self.verify(signer, &signature, statement) {
            Ok(true) if self.policy_unchanged() => Some(ProfileShareSigner::Human(signer.person)),
            Ok(_) => None,
            Err(_) => {
                self.verifier_unavailable.set(true);
                None
            }
        }
    }
}

fn refusal(code: &'static str, field: &str, message: &str) -> Failure {
    Failure::from(&Refusal {
        code,
        field: field.to_owned(),
        message: message.to_owned(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReviewPurpose {
    Handoff,
    Publication,
}

pub(super) fn authorized_packet(
    packet: &ProfileSharePreview,
    policy_path: &Path,
    signature_dir: &Path,
    purpose: ReviewPurpose,
) -> Result<String, Failure> {
    let invalid_policy = || {
        refusal(
            "profile_share_trust_invalid",
            "review",
            "provide the review operator's trusted file of named human signers",
        )
    };
    let policy = read_regular_file(policy_path, u64::from(POLICY_LIMIT) + 1)
        .map_err(|_| invalid_policy())?;
    if policy.len() > usize::from(POLICY_LIMIT) {
        return Err(invalid_policy());
    }
    let text = std::str::from_utf8(&policy).map_err(|_| invalid_policy())?;
    let signers = policy_signers(text).ok_or_else(invalid_policy)?;
    let domain = signers
        .iter()
        .find(|signer| signer.role == ProfileShareRole::DomainExpert);
    let maintainer = signers
        .iter()
        .find(|signer| signer.role == ProfileShareRole::Maintainer);
    if purpose == ReviewPurpose::Publication
        && domain
            .zip(maintainer)
            .is_some_and(|(domain, maintainer)| domain.key == maintainer.key)
    {
        return Err(refusal(
            "profile_share_reviewers_not_distinct",
            "review",
            "the domain expert and maintainer must have different signing keys",
        ));
    }
    let authority = NativeAuthority {
        signers,
        policy_path,
        policy_bytes: &policy,
        signature_dir,
        verifier_unavailable: Cell::new(false),
    };
    let result = match purpose {
        ReviewPurpose::Handoff => authorize_profile_share_handoff(packet, &authority),
        ReviewPurpose::Publication => authorize_profile_share(packet, &authority),
    };
    if authority.verifier_unavailable.get() {
        return Err(refusal(
            "profile_share_verifier_unavailable",
            "review",
            "OpenSSH signature verification could not run",
        ));
    }
    result.map_err(|error| Failure::from(&error))?;
    Ok(packet.canonical_payload())
}
