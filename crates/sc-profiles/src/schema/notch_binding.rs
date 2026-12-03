use super::{Kind, ParamValue, Parameter, Profile, Refusal, State};
use sc_core::command::{ArtifactImpact, ArtifactInputState, ArtifactPolicy, ArtifactStage};
use sc_core::ontology::{NotchProfileBindings, ProfileParameterRef};

/// Which dimensional declarations this artifact reads from a logical notch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotchContext {
    /// Dimensions selected for the sample room.
    Sample,
    /// Dimensions selected for production.
    Production,
}

impl NotchContext {
    fn dimension_fields(self) -> (&'static str, &'static str) {
        match self {
            Self::Sample => ("notch.sample.depth", "notch.sample.width"),
            Self::Production => ("notch.production.depth", "notch.production.width"),
        }
    }
}

/// The role-checked declarations for one notch and one dimensional context.
///
/// Each declaration retains its state, value, evidence and path to resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotchBindingFields<'a> {
    /// The compound notch declaration supplying the shape code.
    pub style: &'a Parameter,
    /// The compound declaration supplying the active depth in millimetres.
    pub depth: &'a Parameter,
    /// The compound declaration supplying the active width in millimetres.
    pub width: &'a Parameter,
    /// The declaration supplying the target encoding.
    pub encoding: &'a Parameter,
}

/// One active logical notch field and its artifact policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotchArtifactField<'a> {
    /// The role in the requested notch, including dimension context when relevant.
    pub role: &'static str,
    /// The actual declaration in the selected edition.
    pub parameter: &'a Parameter,
    /// The artifact's disposition for this declaration.
    pub policy: ArtifactPolicy,
}

/// The fields used by a notch artifact and their combined disposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotchArtifactScope<'a> {
    /// The actual declarations that affect this notch in the requested context.
    pub fields: Vec<NotchArtifactField<'a>>,
    /// The strictest disposition, including preference qualifications.
    pub policy: ArtifactPolicy,
}

impl Profile {
    /// Looks up the shared style and encoding and the selected dimensional context.
    ///
    /// Borrowed fields keep their uncertainty for the consuming artifact's policy.
    ///
    /// # Errors
    /// Refuses a missing declaration or a declaration with the wrong role.
    pub fn notch_binding_fields(
        &self,
        bindings: NotchProfileBindings,
        context: NotchContext,
    ) -> Result<NotchBindingFields<'_>, Refusal> {
        let dimensions = match context {
            NotchContext::Sample => bindings.sample,
            NotchContext::Production => bindings.production,
        };
        let (depth, width) = context.dimension_fields();
        let geometry = |reference, field| {
            self.checked_binding(reference, field, |parameter| {
                parameter.kind == Kind::NotchSpec
            })
        };
        Ok(NotchBindingFields {
            style: geometry(bindings.style, "notch.style")?,
            depth: geometry(dimensions.depth, depth)?,
            width: geometry(dimensions.width, width)?,
            encoding: self.checked_binding(bindings.encoding, "notch.encoding", |parameter| {
                parameter.name == "notch_encoding" && parameter.kind == Kind::Enum
            })?,
        })
    }

    /// Applies artifact uncertainty to the active roles for a logical slit or V notch.
    ///
    /// The requested dimensions are independent of the artifact policy stage.
    /// An open style leaves dimensions and encoding outside the artifact's scope.
    ///
    /// # Errors
    /// Refuses missing or wrong-kind declarations and unsupported physical styles.
    pub fn notch_artifact_scope<'a>(
        &'a self,
        bindings: NotchProfileBindings,
        context: NotchContext,
        stage: ArtifactStage,
    ) -> Result<NotchArtifactScope<'a>, Refusal> {
        let bound = self.notch_binding_fields(bindings, context)?;
        let (depth, width) = context.dimension_fields();
        let field = |role, parameter: &'a Parameter| NotchArtifactField {
            role,
            parameter,
            policy: parameter.artifact_policy(stage, Some(ArtifactImpact::Notch)),
        };
        let mut fields = vec![field("notch.style", bound.style)];
        if !matches!(bound.style.state, State::Unknown | State::Choice) {
            let Some(ParamValue::Notch(spec)) = &bound.style.value else {
                return Err(Refusal {
                    code: "profile_field_missing",
                    field: "notch.style".to_owned(),
                    message: "record the notch style".to_owned(),
                });
            };
            match spec.code.as_str() {
                "slit" => fields.push(field(depth, bound.depth)),
                "V" => {
                    if !matches!(bound.width.state, State::Unknown | State::Choice)
                        && !matches!(&bound.width.value, Some(ParamValue::Notch(spec)) if spec.width_mm.is_some())
                    {
                        return Err(Refusal {
                            code: "profile_field_missing",
                            field: width.to_owned(),
                            message: "record a width for the V notch".to_owned(),
                        });
                    }
                    fields.push(field(depth, bound.depth));
                    fields.push(field(width, bound.width));
                }
                _ => {
                    return Err(Refusal {
                        code: "dialect_notch_geometry_unavailable",
                        field: "notch.style".to_owned(),
                        message: "choose a slit or V for the drawn notch".to_owned(),
                    })
                }
            }
            fields.push(field("notch.encoding", bound.encoding));
        }
        let policies: Vec<_> = fields.iter().map(|field| field.policy).collect();
        let policy = ArtifactPolicy::evaluate(stage, ArtifactInputState::Derived(&policies));
        Ok(NotchArtifactScope { fields, policy })
    }

    fn checked_binding(
        &self,
        reference: ProfileParameterRef,
        field: &str,
        is_right_role: impl FnOnce(&Parameter) -> bool,
    ) -> Result<&Parameter, Refusal> {
        let parameter = self.bound_parameter(reference).ok_or_else(|| Refusal {
            code: "profile_binding_declaration_missing",
            field: field.to_owned(),
            message: "declare this logical identity in the selected profile edition".to_owned(),
        })?;
        if !is_right_role(parameter) {
            return Err(Refusal {
                code: "profile_binding_role_mismatch",
                field: field.to_owned(),
                message: "bind this logical identity to a declaration for the requested role"
                    .to_owned(),
            });
        }
        Ok(parameter)
    }
}
