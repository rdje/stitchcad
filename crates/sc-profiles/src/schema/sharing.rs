use super::{
    content_version, id_is_good, EvidenceLedger, ParamValue, Profile, Refusal, State,
    EVIDENCE_LEDGER_PATH,
};
use crate::registry::{spec_of, Kind, ACCEPTS};
use sc_store::{parse, sha256_hex, FilePath, ProjectStore, Repository, Value};
use std::collections::BTreeMap;

const PUBLIC_PARAMETERS: [&str; 5] = [
    "cut_sew_swap",
    "dxf_version_target",
    "piece_block_required",
    "spline_policy",
    "units",
];
const PUBLIC_PROFILE_FORMAT: &str = "public-factory-profile-1";

/// Read bound for a canonical public packet of registered values.
pub const MAX_PROFILE_SHARE_PACKET_BYTES: u16 = 4096;

/// One sanitized share preview and the digest of its canonical payload.
#[derive(Debug)]
pub struct ProfileSharePreview {
    payload: Value,
    digest: String,
}

impl ProfileSharePreview {
    /// SHA-256 of exactly the bytes returned by `canonical_payload`.
    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// The public payload in its canonical form, ready to write as a review candidate.
    #[must_use]
    pub fn canonical_payload(&self) -> String {
        self.payload.to_text()
    }

    /// The preview result, with the public object and its digest as separate fields.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::Object(BTreeMap::from([
            ("public_profile".to_owned(), self.payload),
            ("sha256".to_owned(), Value::Text(self.digest)),
        ]))
    }

    /// Canonical statement for a person to authorize publication of this exact packet.
    #[must_use]
    pub fn approval_statement(&self, role: ProfileShareRole) -> String {
        Value::Object(BTreeMap::from([
            ("action".to_owned(), Value::Text(role.action().to_owned())),
            (
                "format".to_owned(),
                Value::Text("public-profile-share-decision-1".to_owned()),
            ),
            ("role".to_owned(), Value::Text(role.token().to_owned())),
            ("sha256".to_owned(), Value::Text(self.digest.clone())),
        ]))
        .to_text()
    }
}

/// One human decision required for a public Factory Profile contribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileShareRole {
    /// The contributor consents to release the exact previewed content.
    Contributor,
    /// The sewing or factory expert approves the contribution for use.
    DomainExpert,
    /// The maintainer approves publishing the same contribution.
    Maintainer,
}

impl ProfileShareRole {
    /// The three decisions required before publication, in review order.
    pub const ALL: [Self; 3] = [Self::Contributor, Self::DomainExpert, Self::Maintainer];

    /// Reads a registered role name from the contribution workflow.
    #[must_use]
    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.token() == token)
    }

    /// The stable role name bound into the approval statement.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Contributor => "contributor",
            Self::DomainExpert => "domain-expert",
            Self::Maintainer => "maintainer",
        }
    }

    const fn action(self) -> &'static str {
        match self {
            Self::Contributor => "consent-to-share",
            Self::DomainExpert | Self::Maintainer => "approve-for-publication",
        }
    }
}

/// Actor identified by the trusted contribution verifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileShareSigner<'a> {
    /// The authenticated human's canonical principal, shared across their roles.
    Human(&'a str),
    /// An authenticated automated identity cannot approve.
    Agent,
}

/// Trusted application dependency for authenticating review decisions.
///
/// The host verifies the exact statement, current role assignment and signer identity before
/// returning a signer. A name, caller label or assertion supplied by the contributor grants no
/// authority. The host supplies consistent facts across the decisions for one operation.
pub trait ProfileShareAuthority {
    /// Returns the signer of the precise approval statement, when that signer holds the role.
    fn authenticated_signer(
        &self,
        role: ProfileShareRole,
        statement: &[u8],
    ) -> Option<ProfileShareSigner<'_>>;
}

fn require_human<'a>(
    packet: &ProfileSharePreview,
    authority: &'a impl ProfileShareAuthority,
    role: ProfileShareRole,
) -> Result<&'a str, Refusal> {
    let statement = packet.approval_statement(role);
    match authority.authenticated_signer(role, statement.as_bytes()) {
        Some(ProfileShareSigner::Human(principal)) if !principal.is_empty() => Ok(principal),
        Some(ProfileShareSigner::Agent) => Err(Refusal {
            code: "profile_share_human_required",
            field: role.token().to_owned(),
            message: "only a human may make this contribution decision".to_owned(),
        }),
        _ => Err(Refusal {
            code: "profile_share_approval_missing",
            field: role.token().to_owned(),
            message: "this role has no verified decision for the packet".to_owned(),
        }),
    }
}

/// Checks current contributor consent before the exact public packet goes to reviewers.
///
/// # Errors
/// Refuses missing consent or an automated signer.
pub fn authorize_profile_share_handoff(
    packet: &ProfileSharePreview,
    authority: &impl ProfileShareAuthority,
) -> Result<(), Refusal> {
    require_human(packet, authority, ProfileShareRole::Contributor).map(|_| ())
}

/// Checks current contributor consent and both review approvals for this packet.
///
/// # Errors
/// Refuses a missing authorization, an automated signer or a shared reviewer principal.
/// The refusal identifies the required role without exposing principal or submitted data.
pub fn authorize_profile_share(
    packet: &ProfileSharePreview,
    authority: &impl ProfileShareAuthority,
) -> Result<(), Refusal> {
    authorize_profile_share_handoff(packet, authority)?;
    let domain = require_human(packet, authority, ProfileShareRole::DomainExpert)?;
    let maintainer = require_human(packet, authority, ProfileShareRole::Maintainer)?;
    if domain == maintainer {
        return Err(Refusal {
            code: "profile_share_reviewers_not_distinct",
            field: "review".to_owned(),
            message: "the domain expert and maintainer must be different people".to_owned(),
        });
    }
    Ok(())
}

/// Previews the exact canonical public payload for one saved, private profile edition.
///
/// The payload has registered targets and known interchange settings from a fixed selection.
/// It carries no private identity, free text, measurements, rules, evidence or open values.
/// The digest covers the payload bytes alone. Preview stages no output.
///
/// # Errors
/// A bad pin, absent edition or unreadable profile returns a fixed diagnostic that carries
/// none of the private input.
pub fn preview_profile_share<R: Repository>(
    store: &mut ProjectStore<R>,
    profile_id: &str,
    edition: &str,
) -> Result<ProfileSharePreview, Refusal> {
    let refuse = |code, message: &str| Refusal {
        code,
        field: "factory_profile".to_owned(),
        message: message.to_owned(),
    };
    let invalid_pin = || {
        refuse(
            "profile_share_pin_invalid",
            "give a saved profile identity and exact content version",
        )
    };
    let unreadable = || {
        refuse(
            "profile_share_unavailable",
            "the saved private profile could not be verified",
        )
    };
    let version = content_version(edition).ok_or_else(invalid_pin)?;
    if !id_is_good(profile_id) || version.to_string() != edition {
        return Err(invalid_pin());
    }
    let path = FilePath::new(&format!("profiles/{profile_id}/{edition}.json"))
        .map_err(|_| invalid_pin())?;
    let source = store
        .read_saved_file(&path)
        .map_err(|_| unreadable())?
        .ok_or_else(|| {
            refuse(
                "profile_share_missing",
                "the project has no saved profile at that edition",
            )
        })?;
    let decode = |bytes: &[u8]| {
        let text = std::str::from_utf8(bytes).map_err(|_| unreadable())?;
        parse(text).map_err(|_| unreadable())
    };
    let ledger_path = FilePath::new(EVIDENCE_LEDGER_PATH).map_err(|_| unreadable())?;
    let ledger = match store
        .read_saved_file(&ledger_path)
        .map_err(|_| unreadable())?
    {
        Some(bytes) => EvidenceLedger::read(&decode(&bytes)?).map_err(|_| unreadable())?,
        None => EvidenceLedger::default(),
    };
    let profile =
        Profile::read_with_ledger(&decode(&source)?, &ledger).map_err(|_| unreadable())?;
    if profile.profile_id != profile_id || profile.content_version != version {
        return Err(unreadable());
    }
    let payload = public_profile(&profile);
    let digest = sha256_hex(payload.to_text().as_bytes());
    Ok(ProfileSharePreview { payload, digest })
}

/// Verifies a received packet against its expected digest and the public profile schema.
///
/// The reviewer can inspect the resulting payload without access to the private project.
/// Successful verification establishes the packet structure and contents.
///
/// # Errors
/// Refuses a wrong digest, noncanonical bytes or fields or values outside the public format.
/// The diagnostic carries no submitted content.
pub fn verify_profile_share_packet(
    bytes: &[u8],
    expected_digest: &str,
) -> Result<ProfileSharePreview, Refusal> {
    let invalid = || Refusal {
        code: "profile_share_packet_invalid",
        field: "public_profile".to_owned(),
        message: "the file must contain one canonical public Factory Profile packet".to_owned(),
    };
    if bytes.len() > usize::from(MAX_PROFILE_SHARE_PACKET_BYTES) {
        return Err(invalid());
    }
    let digest = sha256_hex(bytes);
    if digest != expected_digest {
        return Err(Refusal {
            code: "profile_share_digest_mismatch",
            field: "sha256".to_owned(),
            message: "the packet differs from the expected public preview digest".to_owned(),
        });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
    let payload = parse(text).map_err(|_| invalid())?;
    validate_public_payload(&payload).ok_or_else(invalid)?;
    if payload.to_text() != text {
        return Err(invalid());
    }
    Ok(ProfileSharePreview { payload, digest })
}

fn validate_public_payload(payload: &Value) -> Option<()> {
    let fields = payload.as_object()?;
    if fields.len() != 3 || fields.get("format")?.as_text()? != PUBLIC_PROFILE_FORMAT {
        return None;
    }
    let mut registered_targets = ACCEPTS.into_iter();
    for target in fields.get("accepts")?.as_list()? {
        let target = target.as_text()?;
        registered_targets.find(|&registered| registered == target)?;
    }
    let parameters = fields.get("parameters")?.as_object()?;
    for (name, value) in parameters {
        if !PUBLIC_PARAMETERS.contains(&name.as_str()) {
            return None;
        }
        let spec = spec_of(name)?;
        match (spec.kind, value) {
            (Kind::Enum, Value::Text(token)) if spec.tokens.contains(&token.as_str()) => {}
            (Kind::Bool, Value::Bool(_)) => {}
            _ => return None,
        }
    }
    Some(())
}

fn public_profile(profile: &Profile) -> Value {
    let accepts = ACCEPTS
        .iter()
        .filter(|target| profile.accepts.iter().any(|entry| entry == **target))
        .map(|&target| Value::Text(target.to_owned()))
        .collect();
    let parameters = PUBLIC_PARAMETERS
        .into_iter()
        .filter_map(|name| {
            let spec = spec_of(name)?;
            let field = profile
                .parameters
                .iter()
                .find(|field| field.name == name && field.state == State::Known)?;
            let value = match (spec.kind, field.value.as_ref()?) {
                (Kind::Enum, ParamValue::Symbol(symbol)) => {
                    let token = spec.tokens.iter().find(|&&token| token == symbol)?;
                    Value::Text((*token).to_owned())
                }
                (Kind::Bool, ParamValue::Bool(value)) => Value::Bool(*value),
                _ => return None,
            };
            Some((name.to_owned(), value))
        })
        .collect();
    Value::Object(BTreeMap::from([
        (
            "format".to_owned(),
            Value::Text(PUBLIC_PROFILE_FORMAT.to_owned()),
        ),
        ("accepts".to_owned(), Value::List(accepts)),
        ("parameters".to_owned(), Value::Object(parameters)),
    ]))
}
