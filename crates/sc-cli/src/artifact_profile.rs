//! Factory Profile declarations consumed by artifact writers.
use sc_artifacts::{DxfArtifact, DxfDraftNotices, Flattening, LineSemantics, Pattern};
use sc_core::command::{
    ArtifactDisposition, ArtifactImpact, ArtifactInputState, ArtifactPolicy, ArtifactStage,
    DxfGrading, DxfTarget, ExportDxf,
};
use sc_profiles::{Kind, ParamValue, Parameter, Profile, Refusal, Resolve, State, SCHEMA_VERSION};
use sc_store::Value;
use std::collections::BTreeMap;

/// The three Factory Profile fields selecting the DXF unit, dialect and boundary layer mapping.
#[derive(Debug)]
pub struct DxfProfileInputs<'a> {
    profile: &'a Profile,
    target: DxfTarget,
    single_size: bool,
    units: &'a Parameter,
    version: &'a Parameter,
    cut_sew_swap: &'a Parameter,
}

/// How a blocked DXF format field obtains its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DxfFieldResolution {
    /// Follow the profile's authored resolution method.
    Observe(Resolve),
    /// Obtain the selection from the profile's constraint solver.
    SolveChoice,
}

/// The disposition of one DXF format declaration and its next resolution step.
#[derive(Debug)]
pub struct DxfFieldDecision<'a> {
    /// The original declaration, including its name, state, value and provenance.
    pub parameter: &'a Parameter,
    /// The artifact's disposition for this declaration and any required provenance badge.
    pub policy: ArtifactPolicy,
    /// The route to a concrete value for an open declaration.
    pub resolution: Option<DxfFieldResolution>,
}

impl<'a> DxfProfileInputs<'a> {
    /// Borrows the format declarations from the exact selected profile for this request.
    ///
    /// The declarations retain their state, value and resolution path. An offered default
    /// remains part of its declaration. Binding also works when a required value is open.
    ///
    /// # Errors
    /// Refuses a different profile pin, an undeclared target or a missing, repeated or
    /// incorrectly typed format declaration.
    pub fn bind(request: &ExportDxf, profile: &'a Profile) -> Result<Self, Refusal> {
        let pin = request.selected_profile().definition();
        for (field, selected, actual) in [
            (
                "profile_id",
                pin.profile_id.as_str(),
                profile.profile_id.as_str(),
            ),
            (
                "schema_version",
                pin.schema_version.as_str(),
                SCHEMA_VERSION,
            ),
            (
                "content_version",
                pin.content_version.as_str(),
                &profile.content_version.to_string(),
            ),
        ] {
            if selected != actual {
                return Err(Refusal {
                    code: "profile_pin_mismatch",
                    field: field.to_owned(),
                    message: format!("selected {selected}, received {actual}"),
                });
            }
        }
        let target = request.target().token();
        if !profile.accepts.iter().any(|accepted| accepted == target) {
            return Err(Refusal {
                code: "profile_target_not_accepted",
                field: "accepts".to_owned(),
                message: format!("the selected profile does not accept {target}"),
            });
        }
        let require = |name, kind| required_field(profile, name, kind);
        Ok(Self {
            profile,
            target: request.target(),
            single_size: matches!(request.grading(), DxfGrading::SingleSize),
            units: require("units", Kind::Enum)?,
            version: require("dxf_version_target", Kind::Enum)?,
            cut_sew_swap: require("cut_sew_swap", Kind::Bool)?,
        })
    }

    /// The receiver's coordinate unit declaration.
    #[must_use]
    pub const fn units(&self) -> &'a Parameter {
        self.units
    }

    /// The DXF dialect version declaration.
    #[must_use]
    pub const fn version(&self) -> &'a Parameter {
        self.version
    }

    /// The declaration selecting which boundary appears on the cut layer.
    #[must_use]
    pub const fn cut_sew_swap(&self) -> &'a Parameter {
        self.cut_sew_swap
    }

    /// Evaluates only the three DXF format inputs for this request, in declaration role order.
    ///
    /// Units follow the release matrix. The writer also needs a concrete dialect and boundary
    /// layer mapping to encode the file. A choice needs the solver's actual selection.
    #[must_use]
    pub fn format_decisions(&self, stage: ArtifactStage) -> [DxfFieldDecision<'a>; 3] {
        [
            format_decision(self.units, stage, Some(ArtifactImpact::Units)),
            format_decision(self.version, stage, None),
            format_decision(self.cut_sew_swap, stage, None),
        ]
    }

    /// Writes a single-size, named R12 draft using these profile format settings.
    ///
    /// The caller supplies the drawing and its flattening result. This checks serialization
    /// settings and records their uncertainty. Profile geometry and command-source validation
    /// belong to the caller's preparation step.
    ///
    /// # Errors
    /// Refuses an unsupported target, carriage, unit or version, an unresolved format field,
    /// or a drawing the named writer cannot serialize.
    pub fn write_named_draft(
        &self,
        drawing: &Pattern,
        flattening: Flattening,
    ) -> Result<DxfArtifact, Refusal> {
        if self.target != DxfTarget::AamaNamedR12 || !self.single_size {
            return Err(Refusal {
                code: "dialect_unregistered",
                field: "target".to_owned(),
                message: "this draft writer needs dxf-aama-named and a single size".to_owned(),
            });
        }
        let [units, version, swap] = self.format_decisions(ArtifactStage::Draft);
        let unit = require_token(&units, "mm")?;
        let dialect = require_token(&version, "r12")?;
        let ParamValue::Bool(swap_value) = concrete_value(&swap)? else {
            return Err(format_refusal(
                &swap,
                "profile_type_mismatch",
                "a boolean is required",
            ));
        };
        let semantics = if *swap_value {
            LineSemantics::SewAsCut
        } else {
            LineSemantics::CutAsCut
        };
        let fields = [
            (units, Value::Text(unit.to_owned())),
            (version, Value::Text(dialect.to_owned())),
            (swap, Value::Bool(*swap_value)),
        ];
        let notices = DxfDraftNotices {
            assumptions: fields
                .iter()
                .any(|(field, _)| field.policy.disposition() == ArtifactDisposition::Badge),
            preferences: fields
                .iter()
                .any(|(field, _)| field.policy.preference_badge()),
        };
        let mut artifact = sc_artifacts::write_dxf_draft(drawing, semantics, flattening, notices)
            .map_err(|error| draft_refusal("drawing", error.to_string()))?;
        let policy_map = fields
            .into_iter()
            .map(|(field, value)| (field.parameter.name.clone(), format_record(&field, value)));
        let format_record = Value::Object(BTreeMap::from([
            (
                "profile_id".to_owned(),
                Value::Text(self.profile.profile_id.clone()),
            ),
            (
                "schema_version".to_owned(),
                Value::Text(SCHEMA_VERSION.to_owned()),
            ),
            (
                "content_version".to_owned(),
                Value::Text(self.profile.content_version.to_string()),
            ),
            ("fields".to_owned(), Value::Object(policy_map.collect())),
        ]));
        let Value::Object(mut record) = sc_store::parse(&artifact.record)
            .map_err(|error| draft_refusal("record", error.to_string()))?
        else {
            return Err(draft_refusal(
                "record",
                "the DXF record must be an object".to_owned(),
            ));
        };
        record.insert("factory_format".to_owned(), format_record);
        artifact.record = Value::Object(record).to_text();
        Ok(artifact)
    }
}

fn draft_refusal(field: &str, message: String) -> Refusal {
    Refusal {
        code: "dxf_draft_refused",
        field: field.to_owned(),
        message,
    }
}

fn format_refusal(field: &DxfFieldDecision<'_>, code: &'static str, message: &str) -> Refusal {
    Refusal {
        code,
        field: format!("parameters[{}].value", field.parameter.name),
        message: message.to_owned(),
    }
}

fn concrete_value<'a>(field: &DxfFieldDecision<'a>) -> Result<&'a ParamValue, Refusal> {
    if field.policy.disposition() == ArtifactDisposition::Block {
        let message = match field.resolution {
            Some(DxfFieldResolution::Observe(Resolve::AskHuman)) => {
                "ask a person to record the value"
            }
            Some(DxfFieldResolution::SolveChoice) => {
                "select a concrete value with the profile solver"
            }
            None => "record how to resolve this value",
        };
        let code = if field.parameter.name == "cut_sew_swap" {
            "dialect_line_semantics_unresolved"
        } else if field.resolution == Some(DxfFieldResolution::SolveChoice) {
            "profile_choice_unresolved"
        } else {
            "release_unknown_blocking"
        };
        return Err(format_refusal(field, code, message));
    }
    field.parameter.value.as_ref().ok_or_else(|| {
        format_refusal(
            field,
            "profile_field_missing",
            "a concrete format value is required",
        )
    })
}

fn require_token<'a>(field: &DxfFieldDecision<'a>, expected: &str) -> Result<&'a str, Refusal> {
    match concrete_value(field)? {
        ParamValue::Symbol(value) if value == expected => Ok(value),
        ParamValue::Symbol(value) => Err(format_refusal(
            field,
            "dialect_unregistered",
            &format!("the named R12 draft needs {expected}, but the profile holds {value}"),
        )),
        _ => Err(format_refusal(
            field,
            "profile_type_mismatch",
            "a format token is required",
        )),
    }
}

fn format_record(field: &DxfFieldDecision<'_>, value: Value) -> Value {
    let mut entry = BTreeMap::from([
        (
            "disposition".to_owned(),
            Value::Text(field.policy.disposition().token().to_owned()),
        ),
        (
            "preference_badge".to_owned(),
            Value::Bool(field.policy.preference_badge()),
        ),
        (
            "state".to_owned(),
            Value::Text(field.parameter.state.token().to_owned()),
        ),
        ("value".to_owned(), value),
    ]);
    if let Some(provenance) = &field.parameter.provenance {
        entry.insert("provenance".to_owned(), Value::Text(provenance.clone()));
    }
    if !field.parameter.evidence.is_empty() {
        entry.insert(
            "evidence".to_owned(),
            Value::List(
                field
                    .parameter
                    .evidence
                    .iter()
                    .cloned()
                    .map(Value::Text)
                    .collect(),
            ),
        );
    }
    Value::Object(entry)
}

fn format_decision(
    parameter: &Parameter,
    stage: ArtifactStage,
    impact: Option<ArtifactImpact>,
) -> DxfFieldDecision<'_> {
    let evaluate = |state| ArtifactPolicy::evaluate(stage, state);
    let (policy, resolution) = match parameter.state {
        State::Known => (evaluate(ArtifactInputState::Known), None),
        State::Assumed => (evaluate(ArtifactInputState::Assumed), None),
        State::Preference => (evaluate(ArtifactInputState::Preference), None),
        State::Unknown => (
            impact.map_or_else(ArtifactPolicy::requires_resolution, |impact| {
                evaluate(ArtifactInputState::Unknown(impact))
            }),
            parameter.resolve.map(DxfFieldResolution::Observe),
        ),
        State::Choice => (
            ArtifactPolicy::requires_resolution(),
            Some(DxfFieldResolution::SolveChoice),
        ),
    };
    DxfFieldDecision {
        parameter,
        policy,
        resolution,
    }
}

fn required_field<'a>(
    profile: &'a Profile,
    name: &str,
    kind: Kind,
) -> Result<&'a Parameter, Refusal> {
    let refuse = |code, suffix, message| Refusal {
        code,
        field: format!("parameters[{name}]{suffix}"),
        message,
    };
    let mut matching = profile
        .parameters
        .iter()
        .filter(|parameter| parameter.name == name);
    let field = matching.next().ok_or_else(|| {
        refuse(
            "profile_field_missing",
            "",
            format!("declare {name} for this export"),
        )
    })?;
    if matching.next().is_some() {
        return Err(refuse(
            "profile_parameter_repeated",
            "",
            format!("declare {name} once for this export"),
        ));
    }
    if field.kind != kind {
        return Err(refuse(
            "profile_type_mismatch",
            ".type",
            format!(
                "{name} expects {}, found {}",
                kind.token(),
                field.kind.token()
            ),
        ));
    }
    Ok(field)
}
