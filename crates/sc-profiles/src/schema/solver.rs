use super::explanations::{label, symbol_label, value_label};
use super::{Kind, ParamValue, Parameter, Profile, State};
use sc_constraints::{
    Binding, Catalog, Domain, Expr, Limits, Outcome, Problem, ProblemError, Rule, Scope, Symbol,
    TemplatePart, Value, Variable, AST_VERSION,
};
use std::collections::BTreeSet;
use std::fmt;

/// A completed attempt to solve the active scalar rules in a Factory Profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileResolution {
    /// The kernel's feasibility, resource-limit, or arithmetic result.
    pub outcome: Outcome,
    /// The kernel's result rendered using factory field labels.
    pub explanations: Vec<String>,
    /// Unreferenced scalar facts with no finite domain. These still need observation.
    pub unresolved_unbounded_fields: Vec<String>,
}

/// Why a Factory Profile could not supply an input to the constraint solver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileSolveError {
    /// The requested artifact target is absent from the profile's accepted targets.
    TargetNotAccepted(String),
    /// A referenced numeric fact needs an observed value or an authored finite domain.
    MissingFiniteDomain(String),
    /// A field's current in-memory data do not conform to the profile schema.
    InvalidField(String),
    /// The artifact named a field that the profile does not declare.
    MissingArtifactField(String),
    /// The kernel rejected the rule or domain representation.
    Kernel(ProblemError),
}

impl fmt::Display for ProfileSolveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TargetNotAccepted(target) => {
                write!(
                    formatter,
                    "{target} is absent from the profile's accepted targets"
                )
            }
            Self::MissingFiniteDomain(field) => {
                write!(
                    formatter,
                    "{field} needs an observed value or an authored finite domain"
                )
            }
            Self::InvalidField(field) => write!(formatter, "{field} has invalid profile data"),
            Self::MissingArtifactField(field) => {
                write!(formatter, "this artifact needs a declaration for {field}")
            }
            Self::Kernel(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ProfileSolveError {}

impl Profile {
    /// Returns the fields read by profile-wide conditions and conditions for this target.
    ///
    /// Names used only in explanations are not dependencies.
    ///
    /// # Errors
    /// Refuses a target the profile does not accept.
    pub fn artifact_rule_fields(&self, target: &str) -> Result<BTreeSet<&str>, ProfileSolveError> {
        let active = self.active_rules(Some(target))?;
        Ok(condition_fields(&active))
    }

    /// Solves the profile-wide rules, plus any rules for the requested artifact target.
    ///
    /// Domains and bindings come from the profile in declaration order. Unknown facts are held open.
    /// The result describes only discrete feasibility. Structured parameter data remain in the profile.
    ///
    /// # Errors
    ///
    /// Returns a field-linked error for an invalid binding, a referenced field without a finite
    /// domain, or a requested target outside `accepts`. Kernel validation errors are preserved.
    pub fn solve_constraints(
        &self,
        target: Option<&str>,
        limits: Limits,
    ) -> Result<ProfileResolution, ProfileSolveError> {
        self.solve_excluding(target, None, limits, &[])
    }

    pub(super) fn solve_excluding(
        &self,
        target: Option<&str>,
        artifact_fields: Option<&[&str]>,
        limits: Limits,
        exclusions: &[Rule],
    ) -> Result<ProfileResolution, ProfileSolveError> {
        let active = self.active_rules(target)?;
        let used = condition_fields(&active);
        let reachable = if let Some(fields) = artifact_fields {
            for name in fields {
                if !self
                    .parameters
                    .iter()
                    .any(|parameter| parameter.name == *name)
                {
                    return Err(ProfileSolveError::MissingArtifactField(field_path(name)));
                }
            }
            let mut reachable = used.clone();
            reachable.extend(fields.iter().copied());
            Some(reachable)
        } else {
            None
        };
        let mut variables = Vec::new();
        let mut boolean_restrictions = Vec::new();
        let mut unresolved_unbounded_fields = Vec::new();
        for parameter in &self.parameters {
            if reachable
                .as_ref()
                .is_some_and(|fields| !fields.contains(parameter.name.as_str()))
            {
                continue;
            }
            if !matches!(parameter.kind, Kind::Bool | Kind::Enum | Kind::F32) {
                continue;
            }
            if unbounded_fact(parameter) {
                let field = field_path(&parameter.name);
                if used.contains(parameter.name.as_str()) {
                    return Err(ProfileSolveError::MissingFiniteDomain(field));
                }
                unresolved_unbounded_fields.push(field);
                continue;
            }
            let variable = variable(parameter)?;
            if let (Kind::Bool, [ParamValue::Bool(allowed)]) =
                (parameter.kind, parameter.domain.as_slice())
            {
                boolean_restrictions.push(boolean_domain_rule(&variable, *allowed));
            }
            variables.push(variable);
        }
        let mut rules = active
            .into_iter()
            .map(|rule| bound_rule(rule, &self.parameters, reachable.as_ref()))
            .collect::<Result<Vec<_>, _>>()?;
        rules.extend(boolean_restrictions);
        rules.extend_from_slice(exclusions);
        let problem =
            Problem::new(AST_VERSION, variables, rules).map_err(ProfileSolveError::Kernel)?;
        let outcome = problem.solve(limits);
        let catalog = Catalog {
            known_fact: "The recorded value for {field} is {value}.".to_owned(),
            assumed_fact: "The assumed value for {field} is {value}.".to_owned(),
            open_fact: "The value for {field} is not known. Feasible answers are {values}."
                .to_owned(),
            open_fact_none: "The value for {field} is not known. No feasible answer was found."
                .to_owned(),
            preference_overridden:
                "The selected value for {field} is {value}. The preferred value was {values}."
                    .to_owned(),
            ..Catalog::english()
        };
        let explanations = problem.explain(&outcome, &catalog);
        Ok(ProfileResolution {
            outcome,
            explanations,
            unresolved_unbounded_fields,
        })
    }

    fn active_rules(&self, target: Option<&str>) -> Result<Vec<&Rule>, ProfileSolveError> {
        if let Some(target) = target {
            if !self.accepts.iter().any(|accepted| accepted == target) {
                return Err(ProfileSolveError::TargetNotAccepted(target.to_owned()));
            }
        }
        Ok(self
            .rules
            .iter()
            .filter(|rule| match &rule.scope {
                Scope::Profile => true,
                Scope::Artifact(artifact) => Some(artifact.as_str()) == target,
            })
            .collect())
    }
}

fn field_path(name: &str) -> String {
    format!("parameters[{name}]")
}

fn unbounded_fact(parameter: &Parameter) -> bool {
    parameter.kind == Kind::F32 && parameter.state == State::Unknown && parameter.domain.is_empty()
}

fn condition_fields<'a>(rules: &[&'a Rule]) -> BTreeSet<&'a str> {
    let mut fields = BTreeSet::new();
    for rule in rules {
        collect_parameters(&rule.condition, &mut fields);
    }
    fields
}

fn collect_parameters<'a>(expr: &'a Expr, names: &mut BTreeSet<&'a str>) {
    match expr {
        Expr::Is(name, _) | Expr::OneOf(name, _) => {
            names.insert(name);
        }
        Expr::Same(left, right) => {
            names.insert(left);
            names.insert(right);
        }
        Expr::Compare(_, left, right) => {
            names.extend(
                left.terms
                    .iter()
                    .chain(&right.terms)
                    .map(|(_, name)| name.as_str()),
            );
        }
        Expr::Not(condition) => collect_parameters(condition, names),
        Expr::All(conditions) | Expr::Any(conditions) => {
            for condition in conditions {
                collect_parameters(condition, names);
            }
        }
        Expr::Implies(premise, consequence) => {
            collect_parameters(premise, names);
            collect_parameters(consequence, names);
        }
    }
}

fn bound_rule(
    source: &Rule,
    parameters: &[Parameter],
    reachable: Option<&BTreeSet<&str>>,
) -> Result<Rule, ProfileSolveError> {
    let mut rule = source.clone();
    for part in &mut rule.template {
        match part {
            TemplatePart::Label(name) => {
                let display = parameters
                    .iter()
                    .find(|parameter| parameter.name == *name)
                    .and_then(|parameter| label(&parameter.name))
                    .ok_or_else(|| ProfileSolveError::InvalidField(field_path(name)))?;
                *part = TemplatePart::Text(display.to_owned());
            }
            TemplatePart::ValueOf(name) => {
                let display_only = reachable.is_some_and(|fields| !fields.contains(name.as_str()));
                if let Some(parameter) = parameters
                    .iter()
                    .find(|field| field.name == *name && (display_only || unbounded_fact(field)))
                {
                    let display = value_label(parameter)
                        .ok_or_else(|| ProfileSolveError::InvalidField(field_path(name)))?;
                    *part = TemplatePart::Text(display);
                }
            }
            _ => {}
        }
    }
    Ok(rule)
}

fn variable(parameter: &Parameter) -> Result<Variable, ProfileSolveError> {
    let field = field_path(&parameter.name);
    let invalid = || ProfileSolveError::InvalidField(field.clone());
    let display = label(&parameter.name).ok_or_else(invalid)?;
    let domain = match parameter.kind {
        Kind::Bool => {
            let first = match parameter.domain.as_slice() {
                [] => false,
                [ParamValue::Bool(first)] => *first,
                [ParamValue::Bool(first), ParamValue::Bool(second)] if first != second => *first,
                _ => return Err(invalid()),
            };
            Domain::Bool {
                first,
                yes: "yes".to_owned(),
                no: "no".to_owned(),
            }
        }
        Kind::Enum => {
            let spec = super::spec_of(&parameter.name)
                .filter(|spec| spec.kind == Kind::Enum)
                .ok_or_else(invalid)?;
            let values = parameter
                .domain
                .iter()
                .map(|value| {
                    let ParamValue::Symbol(token) = value else {
                        return Err(invalid());
                    };
                    if !spec.tokens.contains(&token.as_str()) {
                        return Err(invalid());
                    }
                    let label = symbol_label(token).ok_or_else(invalid)?;
                    Ok(Symbol {
                        token: token.clone(),
                        label: label.to_owned(),
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let excluded: Vec<_> = spec
                .tokens
                .iter()
                .copied()
                .filter(|token| !values.iter().any(|value| value.token.as_str() == *token))
                .map(str::to_owned)
                .collect();
            if excluded.is_empty() {
                Domain::Enum(values)
            } else {
                Domain::RestrictedEnum {
                    allowed: values,
                    excluded,
                }
            }
        }
        Kind::F32 => {
            let values = if parameter.domain.is_empty() {
                std::slice::from_ref(parameter.value.as_ref().ok_or_else(invalid)?)
            } else {
                parameter.domain.as_slice()
            };
            let values = values
                .iter()
                .map(|value| match value {
                    ParamValue::Number(number) => Ok(*number),
                    _ => Err(invalid()),
                })
                .collect::<Result<Vec<_>, _>>()?;
            Domain::Numbers {
                values,
                unit: Some("mm".to_owned()),
            }
        }
        _ => return Err(invalid()),
    };
    let held = || match (parameter.kind, parameter.value.as_ref()) {
        (Kind::Bool, Some(ParamValue::Bool(value))) => Ok(Value::Bool(*value)),
        (Kind::Enum, Some(ParamValue::Symbol(value))) => Ok(Value::Symbol(value.clone())),
        (Kind::F32, Some(ParamValue::Number(value))) => Ok(Value::Number(*value)),
        _ => Err(invalid()),
    };
    let binding = match parameter.state {
        State::Known => Binding::Known(held()?),
        State::Assumed => Binding::Assumed(held()?),
        State::Preference => Binding::Preference(held()?),
        State::Unknown => Binding::Unknown,
        State::Choice => Binding::Choice,
    };
    Ok(Variable {
        name: parameter.name.clone(),
        field,
        label: display.to_owned(),
        domain,
        binding,
        evidence: parameter.evidence.clone(),
    })
}

fn boolean_domain_rule(variable: &Variable, allowed: bool) -> Rule {
    // The Boolean kernel domain gives both values a label. A singleton still
    // constrains the variable while preserving its original binding state.
    let value = if allowed { "yes" } else { "no" };
    let mut rule = Rule::hard(
        &format!("$boolean-domain-{}", variable.name),
        vec![TemplatePart::Text(format!(
            "The profile permits only {value} for {}.",
            variable.label
        ))],
        Expr::Is(variable.name.clone(), Value::Bool(allowed)),
    );
    rule.provenance.push(format!("{}.domain", variable.field));
    rule
}
