use super::{Kind, ParamValue, Parameter, Profile, Refusal, State};
use sc_artifacts::NotchGeometry;
use sc_constraints::Rational;
use sc_core::command::{
    ArtifactDisposition, ArtifactImpact, ArtifactInputState, ArtifactPolicy, ArtifactStage,
};
use sc_core::ontology::{NotchDimensionBindings, NotchProfileBindings, ProfileParameterRef};
use sc_geometry::MAX_COORDINATE;

/// Which dimensional declarations this artifact reads from a logical notch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotchContext {
    /// Dimensions selected for the sample room.
    Sample,
    /// Dimensions selected for production.
    Production,
}

impl NotchContext {
    fn dimensions(self, bindings: NotchProfileBindings) -> NotchDimensionBindings {
        match self {
            Self::Sample => bindings.sample,
            Self::Production => bindings.production,
        }
    }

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
    /// The dimensional context chosen for this notch.
    pub context: NotchContext,
    /// The actual declarations that affect this notch in the requested context.
    pub fields: Vec<NotchArtifactField<'a>>,
    /// The strictest disposition, including preference qualifications.
    pub policy: ArtifactPolicy,
}

impl NotchArtifactScope<'_> {
    /// Prepares the physical stroke geometry while leaving the scoped provenance available.
    ///
    /// A permitted open observation yields [`NotchGeometry::Open`].
    ///
    /// # Errors
    /// Refuses a blocking observation, an unsupported encoding or an invalid dimension.
    pub fn drawn_notch_geometry(&self) -> Result<NotchGeometry, Refusal> {
        if let Some(blocked) = self
            .fields
            .iter()
            .find(|field| field.policy.disposition() == ArtifactDisposition::Block)
        {
            let (code, message) = if blocked.parameter.state == State::Choice {
                (
                    "profile_choice_unresolved",
                    "select a value for this notch field",
                )
            } else {
                (
                    "release_unknown_blocking",
                    "ask a person to record this notch field",
                )
            };
            return Err(notch_refusal(code, blocked.role, message));
        }
        if self
            .fields
            .iter()
            .any(|field| field.parameter.state == State::Unknown)
        {
            return Ok(NotchGeometry::Open);
        }
        match self.observed_value("notch.encoding")? {
            ParamValue::Symbol(encoding) if encoding == "drawn_geometry" => {}
            _ => {
                return Err(notch_refusal(
                    "dialect_notch_encoding_unavailable",
                    "notch.encoding",
                    "choose drawn geometry for this writer",
                ))
            }
        }
        let (depth, width) = self.context.dimension_fields();
        let depth_um = notch_dimension_um(self.dimensions(depth)?.depth_mm).ok_or_else(|| {
            notch_refusal(
                "profile_notch_depth_invalid",
                depth,
                "record a depth that rounds to a positive micrometre length",
            )
        })?;
        match self.dimensions("notch.style")?.code.as_str() {
            "slit" => Ok(NotchGeometry::Slit { depth_um }),
            "V" => {
                let width_um = self
                    .dimensions(width)?
                    .width_mm
                    .and_then(notch_dimension_um)
                    .ok_or_else(|| {
                        notch_refusal(
                            "profile_notch_width_invalid",
                            width,
                            "record a width that rounds to a positive micrometre length",
                        )
                    })?;
                Ok(NotchGeometry::V { depth_um, width_um })
            }
            _ => Err(notch_refusal(
                "dialect_notch_geometry_unavailable",
                "notch.style",
                "choose a slit or V for the drawn notch",
            )),
        }
    }

    fn observed_value(&self, role: &'static str) -> Result<&ParamValue, Refusal> {
        self.fields
            .iter()
            .find(|field| field.role == role)
            .and_then(|field| field.parameter.value.as_ref())
            .ok_or_else(|| notch_refusal("profile_field_missing", role, "record the notch value"))
    }

    fn dimensions(&self, role: &'static str) -> Result<&super::NotchSpec, Refusal> {
        let ParamValue::Notch(spec) = self.observed_value(role)? else {
            return Err(notch_refusal(
                "profile_binding_role_mismatch",
                role,
                "record a notch shape declaration",
            ));
        };
        Ok(spec)
    }
}

fn notch_refusal(code: &'static str, field: &str, message: &str) -> Refusal {
    Refusal {
        code,
        field: field.to_owned(),
        message: message.to_owned(),
    }
}

/// Converts an exact millimetre dimension to a positive, in-range notch length.
/// Rounds to the nearest micrometre, with ties away from zero.
#[must_use]
pub fn notch_dimension_um(dimension_mm: Rational) -> Option<i64> {
    let dimension = dimension_mm.checked_mul(Rational::int(1_000))?;
    let denominator = dimension.denominator();
    let numerator = dimension.numerator();
    if numerator <= 0 {
        return None;
    }
    let remainder = numerator % denominator;
    let rounded = numerator / denominator + i128::from(remainder >= denominator - remainder);
    i64::try_from(rounded)
        .ok()
        .filter(|dimension| (1..=MAX_COORDINATE).contains(dimension))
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
        let dimensions = context.dimensions(bindings);
        let (depth, width) = context.dimension_fields();
        Ok(NotchBindingFields {
            style: self.notch_spec(bindings.style, "notch.style")?,
            depth: self.notch_spec(dimensions.depth, depth)?,
            width: self.notch_spec(dimensions.width, width)?,
            encoding: self.notch_encoding(bindings.encoding)?,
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
        self.notch_artifact_scope_using(bindings, context, stage, Ok)
    }

    /// Applies the artifact policy to used roles with a caller-provided effective declaration.
    ///
    /// The caller can compose job layers when a role is reached. The effective style controls
    /// whether the scope progresses to dimensions and encoding.
    ///
    /// # Errors
    /// Refuses invalid roles, preparation failures and mismatched effective declarations.
    pub fn notch_artifact_scope_using<'a>(
        &'a self,
        bindings: NotchProfileBindings,
        context: NotchContext,
        stage: ArtifactStage,
        effective: impl Fn(&'a Parameter) -> Result<&'a Parameter, Refusal>,
    ) -> Result<NotchArtifactScope<'a>, Refusal> {
        let field = |role, parameter: &'a Parameter| NotchArtifactField {
            role,
            parameter,
            policy: parameter.artifact_policy(stage, Some(ArtifactImpact::Notch)),
        };
        let selected = |parameter: &'a Parameter, role| {
            let chosen = effective(parameter)?;
            if chosen.name != parameter.name || chosen.kind != parameter.kind {
                return Err(notch_refusal(
                    "profile_binding_role_mismatch",
                    role,
                    "keep the declared field name and kind when composing this notch role",
                ));
            }
            Ok(chosen)
        };
        let style = selected(
            self.notch_spec(bindings.style, "notch.style")?,
            "notch.style",
        )?;
        let mut fields = vec![field("notch.style", style)];
        if !matches!(style.state, State::Unknown | State::Choice) {
            let Some(ParamValue::Notch(spec)) = &style.value else {
                return Err(Refusal {
                    code: "profile_field_missing",
                    field: "notch.style".to_owned(),
                    message: "record the notch style".to_owned(),
                });
            };
            if !matches!(spec.code.as_str(), "slit" | "V") {
                return Err(Refusal {
                    code: "dialect_notch_geometry_unavailable",
                    field: "notch.style".to_owned(),
                    message: "choose a slit or V for the drawn notch".to_owned(),
                });
            }
            let dimensions = context.dimensions(bindings);
            let (depth, width) = context.dimension_fields();
            fields.push(field(
                depth,
                selected(self.notch_spec(dimensions.depth, depth)?, depth)?,
            ));
            if spec.code == "V" {
                let declared = selected(self.notch_spec(dimensions.width, width)?, width)?;
                if !matches!(declared.state, State::Unknown | State::Choice)
                    && !matches!(&declared.value, Some(ParamValue::Notch(spec)) if spec.width_mm.is_some())
                {
                    return Err(Refusal {
                        code: "profile_field_missing",
                        field: width.to_owned(),
                        message: "record a width for the V notch".to_owned(),
                    });
                }
                fields.push(field(width, declared));
            }
            fields.push(field(
                "notch.encoding",
                selected(self.notch_encoding(bindings.encoding)?, "notch.encoding")?,
            ));
        }
        let policies: Vec<_> = fields.iter().map(|field| field.policy).collect();
        let policy = ArtifactPolicy::evaluate(stage, ArtifactInputState::Derived(&policies));
        Ok(NotchArtifactScope {
            context,
            fields,
            policy,
        })
    }

    fn notch_spec(
        &self,
        reference: ProfileParameterRef,
        role: &str,
    ) -> Result<&Parameter, Refusal> {
        self.checked_binding(reference, role, |parameter| {
            parameter.kind == Kind::NotchSpec
        })
    }

    fn notch_encoding(&self, reference: ProfileParameterRef) -> Result<&Parameter, Refusal> {
        self.checked_binding(reference, "notch.encoding", |parameter| {
            parameter.name == "notch_encoding" && parameter.kind == Kind::Enum
        })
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
