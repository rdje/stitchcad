use super::{Layer, ParamValue, Parameter, Reader, Refusal, State};
use std::collections::BTreeSet;
use std::fmt;

/// One submitted declaration for a field, with its authority and exact source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerDeclaration<'a> {
    /// Authority of this declaration.
    pub layer: Layer,
    /// A caller-supplied source name or pinned reference.
    pub source: &'a str,
    /// The original typed declaration.
    pub parameter: &'a Parameter,
}

/// A conflict that prevents the field from being composed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositionConflict {
    /// The restrictions and the factory's permitted values have no common value.
    EmptyDomain,
    /// A fixed factory value is outside the permitted domain.
    FactoryValueExcluded,
    /// Two declarations at the winning precedence differ.
    EqualPrecedence,
}

/// Why a set of declarations could not be composed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompositionError<'a> {
    /// A source supplied an invalid declaration.
    Invalid {
        /// The original input.
        input: LayerDeclaration<'a>,
        /// The fields and reasons that need repair.
        refusals: Vec<Refusal>,
    },
    /// The supplied sources cannot produce a field at the requested precedence.
    Conflict {
        /// Why the field could not be composed.
        reason: CompositionConflict,
        /// The declarations involved, including their original sources.
        inputs: Vec<LayerDeclaration<'a>>,
    },
}

impl fmt::Display for CompositionError<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { input, refusals } => {
                write!(out, "{} ({})", input.source, input.layer.token())?;
                for refusal in refusals {
                    write!(out, "\n{refusal}")?;
                }
                Ok(())
            }
            Self::Conflict { reason, inputs } => {
                let message = match reason {
                    CompositionConflict::EmptyDomain => {
                        "The layers have no permitted value in common."
                    }
                    CompositionConflict::FactoryValueExcluded => {
                        "The fixed factory value is outside the permitted domain."
                    }
                    CompositionConflict::EqualPrecedence => {
                        "The declarations disagree at the winning precedence."
                    }
                };
                write!(out, "{message}")?;
                for input in inputs {
                    write!(
                        out,
                        "\nparameters[{}] from {} ({})",
                        input.parameter.name,
                        input.source,
                        input.layer.token()
                    )?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for CompositionError<'_> {}

/// The effective declaration for one field, alongside its source decisions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposedParameter<'a> {
    /// Which source supplies the declaration. Restrictions alone supply only a domain.
    pub selected: Option<LayerDeclaration<'a>>,
    /// The permitted values in selection order, or no finite domain.
    pub allowed: Option<Vec<ParamValue>>,
    /// The original hard restrictions that narrowed this field.
    pub restrictions: Vec<LayerDeclaration<'a>>,
    /// Other declarations superseded by the selected source.
    pub overridden: Vec<LayerDeclaration<'a>>,
    /// Optional values the permitted domain excluded.
    pub excluded: Vec<LayerDeclaration<'a>>,
}

impl ComposedParameter<'_> {
    /// Copies the chosen declaration with any supported effective domain and valid offered default.
    ///
    /// The original value, state, evidence and provenance come from the selected declaration.
    /// An excluded offered default remains available through the selected source.
    #[must_use]
    pub fn effective_declaration(&self) -> Option<Parameter> {
        let mut parameter = self.selected?.parameter.clone();
        if let Some(allowed) = &self.allowed {
            if parameter.kind.permits_domain() {
                parameter.domain.clone_from(allowed);
            }
            if parameter
                .default
                .as_ref()
                .is_some_and(|value| !allowed.contains(value))
            {
                parameter.default = None;
            }
        }
        Some(parameter)
    }
}

/// Composes one registered field in the roadmap's precedence order.
///
/// Hard restrictions use a fixed value or an explicit finite domain. A restriction narrows
/// the choices and cannot supply an observation. A factory override retains its declared
/// state, including an open observation. A factory's declared domain remains a capability
/// limit when its preferred value is excluded. Preference and default layers hold
/// preferences with provenance. Source labels order equivalent declarations deterministically.
///
/// # Errors
/// Returns the exact source for invalid input, or all implicated declarations for a conflict.
pub fn compose_parameter<'a>(
    layers: &[LayerDeclaration<'a>],
) -> Result<Option<ComposedParameter<'a>>, CompositionError<'a>> {
    let mut ordered = layers.to_vec();
    ordered.sort_by_key(|input| (input.layer, input.source));
    let Some(first) = ordered.first() else {
        return Ok(None);
    };
    let field_name = &first.parameter.name;
    let mut source_keys = BTreeSet::new();
    for input in &ordered {
        validate(*input, field_name, &mut source_keys)?;
    }
    let hard_end = ordered.partition_point(|input| input.layer == Layer::HardRestriction);
    let (restrictions, settings) = ordered.split_at(hard_end);
    let mut allowed: Option<Vec<ParamValue>> = None;
    let mut domain_sources = Vec::new();
    for &input in &ordered {
        let parameter = input.parameter;
        let domain = match input.layer {
            Layer::HardRestriction => parameter
                .value
                .as_ref()
                .map_or(parameter.domain.as_slice(), std::slice::from_ref),
            Layer::FactoryOverride if !parameter.domain.is_empty() => &parameter.domain,
            _ => continue,
        };
        domain_sources.push(input);
        if let Some(current) = &mut allowed {
            current.retain(|value| domain.contains(value));
            if current.is_empty() {
                return Err(conflict(
                    CompositionConflict::EmptyDomain,
                    &domain_sources,
                    None,
                ));
            }
        } else {
            allowed = Some(domain.to_vec());
        }
    }

    let mut composed = ComposedParameter {
        selected: None,
        allowed: allowed.clone(),
        restrictions: restrictions.to_vec(),
        overridden: Vec::new(),
        excluded: Vec::new(),
    };
    for &input in settings {
        if composed
            .selected
            .is_some_and(|winner| winner.layer < input.layer)
        {
            composed.overridden.push(input);
            continue;
        }
        let declaration = input.parameter;
        let narrowed = if declaration.domain.is_empty() {
            allowed.clone()
        } else {
            Some(
                declaration
                    .domain
                    .iter()
                    .filter(|value| {
                        allowed
                            .as_ref()
                            .is_none_or(|allowed| allowed.contains(value))
                    })
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        };
        let empty = narrowed.as_ref().is_some_and(Vec::is_empty);
        let excluded = narrowed.as_ref().is_some_and(|domain| {
            declaration
                .value
                .as_ref()
                .is_some_and(|value| !domain.contains(value))
        });
        if empty || excluded {
            if input.layer == Layer::FactoryOverride && declaration.state != State::Preference {
                let reason = if excluded {
                    CompositionConflict::FactoryValueExcluded
                } else {
                    CompositionConflict::EmptyDomain
                };
                let extra = (!domain_sources.contains(&input)).then_some(input);
                return Err(conflict(reason, &domain_sources, extra));
            }
            composed.excluded.push(input);
        } else if let Some(winner) = composed.selected {
            if winner.parameter != declaration {
                return Err(conflict(
                    CompositionConflict::EqualPrecedence,
                    &[winner],
                    Some(input),
                ));
            }
            composed.overridden.push(input);
        } else {
            composed.allowed = narrowed;
            composed.selected = Some(input);
        }
    }
    Ok(Some(composed))
}

fn validate<'a>(
    input: LayerDeclaration<'a>,
    field_name: &str,
    source_keys: &mut BTreeSet<(Layer, &'a str)>,
) -> Result<(), CompositionError<'a>> {
    let mut reader = Reader {
        refusals: Vec::new(),
    };
    let parameter = input.parameter;
    let field = format!("parameters[{}]", parameter.name);
    let message = if parameter.name != field_name {
        Some("All contributing declarations must name the same field.")
    } else if input.source.trim().is_empty() || !source_keys.insert((input.layer, input.source)) {
        Some("Each layer declaration needs a distinct, nonblank source.")
    } else {
        match input.layer {
            Layer::HardRestriction
                if parameter.state != State::Known
                    && !(parameter.state == State::Choice && !parameter.domain.is_empty()) =>
            {
                Some("A hard restriction needs a fixed value or a finite choice domain.")
            }
            Layer::Preference | Layer::Default if parameter.state != State::Preference => {
                Some("A preference or default must hold a preference with provenance.")
            }
            _ => None,
        }
    };
    if let Some(message) = message {
        reader.refuse("profile_layer_invalid", &field, message.to_owned());
    } else {
        reader.parameter(&parameter.to_value(), 0, &mut BTreeSet::new());
    }
    if reader.refusals.is_empty() {
        Ok(())
    } else {
        Err(CompositionError::Invalid {
            input,
            refusals: reader.refusals,
        })
    }
}

fn conflict<'a>(
    reason: CompositionConflict,
    related: &[LayerDeclaration<'a>],
    input: Option<LayerDeclaration<'a>>,
) -> CompositionError<'a> {
    let mut inputs = related.to_vec();
    inputs.extend(input);
    CompositionError::Conflict { reason, inputs }
}
