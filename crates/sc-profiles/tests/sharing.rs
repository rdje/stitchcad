//! Exact authorization statements and independent human review for a public packet.
#![allow(clippy::expect_used)]

use sc_profiles::{
    authorize_profile_share, verify_profile_share_packet, ProfileShareAuthority,
    ProfileSharePreview, ProfileShareRole, ProfileShareSigner,
};
use sc_store::{parse, sha256_hex};

struct Decisions(Vec<(ProfileShareRole, String, ProfileShareSigner<'static>)>);

impl ProfileShareAuthority for Decisions {
    fn authenticated_signer(
        &self,
        role: ProfileShareRole,
        statement: &[u8],
    ) -> Option<ProfileShareSigner<'_>> {
        self.0
            .iter()
            .find(|(seat, signed, _)| *seat == role && signed.as_bytes() == statement)
            .map(|&(_, _, signer)| signer)
    }
}

fn packet(units: &str) -> ProfileSharePreview {
    let text = parse(&format!(
        r#"{{"format":"public-factory-profile-1","accepts":["dxf-aama-named"],"parameters":{{"units":"{units}"}}}}"#
    ))
    .expect("packet value")
    .to_text();
    let bytes = text.as_bytes();
    verify_profile_share_packet(bytes, &sha256_hex(bytes)).expect("canonical packet")
}

fn approvals(packet: &ProfileSharePreview, maintainer: ProfileShareSigner<'static>) -> Decisions {
    let choices = [
        (
            ProfileShareRole::Contributor,
            ProfileShareSigner::Human("contributor-a"),
        ),
        (
            ProfileShareRole::DomainExpert,
            ProfileShareSigner::Human("reviewer-b"),
        ),
        (ProfileShareRole::Maintainer, maintainer),
    ];
    Decisions(
        choices
            .into_iter()
            .map(|(role, signer)| (role, packet.approval_statement(role), signer))
            .collect(),
    )
}

#[test]
fn decisions_are_bound_to_the_exact_packet_and_role() {
    let reviewed = packet("mm");
    let authority = approvals(&reviewed, ProfileShareSigner::Human("reviewer-c"));
    let statement = reviewed.approval_statement(ProfileShareRole::Contributor);
    let expected = parse(&format!(
        r#"{{"action":"consent-to-share","format":"public-profile-share-decision-1","role":"contributor","sha256":"{}"}}"#,
        reviewed.digest()
    ))
    .expect("approval shape");
    assert_eq!(statement, expected.to_text());
    assert_ne!(
        reviewed.approval_statement(ProfileShareRole::DomainExpert),
        reviewed.approval_statement(ProfileShareRole::Maintainer)
    );
    authorize_profile_share(&reviewed, &authority).expect("all three human decisions match");

    let changed = packet("cm");
    let refusal = authorize_profile_share(&changed, &authority).expect_err("old approvals");
    assert_eq!(refusal.code, "profile_share_approval_missing");
    assert_eq!(refusal.field, "contributor");
    assert!(!refusal.to_string().contains("contributor-a"));

    let mut wrong_role = authority;
    for (role, statement, _) in &mut wrong_role.0 {
        if *role == ProfileShareRole::DomainExpert {
            *statement = reviewed.approval_statement(ProfileShareRole::Maintainer);
        }
    }
    let refusal = authorize_profile_share(&reviewed, &wrong_role).expect_err("wrong role");
    assert_eq!(refusal.code, "profile_share_approval_missing");
    assert_eq!(refusal.field, "domain-expert");
}

#[test]
fn each_role_requires_a_human_and_the_reviewers_must_be_distinct() {
    let reviewed = packet("mm");
    for role in [
        ProfileShareRole::Contributor,
        ProfileShareRole::DomainExpert,
        ProfileShareRole::Maintainer,
    ] {
        let mut authority = approvals(&reviewed, ProfileShareSigner::Human("reviewer-c"));
        authority.0.retain(|(seat, _, _)| *seat != role);
        let refusal = authorize_profile_share(&reviewed, &authority).expect_err("unfilled role");
        assert_eq!(refusal.code, "profile_share_approval_missing");
        assert_eq!(refusal.field, role.token());
        authority.0.push((
            role,
            reviewed.approval_statement(role),
            ProfileShareSigner::Agent,
        ));
        let refusal = authorize_profile_share(&reviewed, &authority).expect_err("agent");
        assert_eq!(refusal.code, "profile_share_human_required");
        assert_eq!(refusal.field, role.token());
    }
    let authority = approvals(&reviewed, ProfileShareSigner::Human("reviewer-b"));
    let refusal = authorize_profile_share(&reviewed, &authority).expect_err("same reviewer");
    assert_eq!(refusal.code, "profile_share_reviewers_not_distinct");
    assert!(!refusal.to_string().contains("reviewer-b"));
}
