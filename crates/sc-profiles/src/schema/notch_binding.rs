use super::{Kind, Parameter, Profile, Refusal};
use sc_core::ontology::{NotchProfileBindings, ProfileParameterRef};

/// Which dimensional declarations this artifact reads from a logical notch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotchContext {
    /// Dimensions selected for the sample room.
    Sample,
    /// Dimensions selected for production.
    Production,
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
        let (dimensions, depth, width) = match context {
            NotchContext::Sample => (bindings.sample, "notch.sample.depth", "notch.sample.width"),
            NotchContext::Production => (
                bindings.production,
                "notch.production.depth",
                "notch.production.width",
            ),
        };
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
