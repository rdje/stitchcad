//! Factory Profile declarations consumed by artifact writers.
use sc_core::command::ExportDxf;
use sc_profiles::{Kind, Parameter, Profile, Refusal, SCHEMA_VERSION};

/// The three Factory Profile fields selecting the DXF unit, dialect and boundary layer mapping.
#[derive(Debug)]
pub struct DxfProfileInputs<'a> {
    units: &'a Parameter,
    version: &'a Parameter,
    cut_sew_swap: &'a Parameter,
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
