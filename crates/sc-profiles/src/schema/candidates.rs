use super::{Profile, ProfileResolution, ProfileSolveError};
use sc_constraints::{Expr, Limits, Origin, Outcome, Rule, Solution, TemplatePart};

/// Why a concrete profile candidate failed a geometric check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeometryRejection {
    /// The implicated profile fields.
    pub fields: Vec<String>,
    /// A description from the checker.
    pub message: String,
}

/// Why a search ended after reaching discrete feasibility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CandidateStop {
    /// The caller's candidate count budget was reached.
    AttemptLimit,
    /// No alternative choice or preference assignment remained.
    NoAlternative,
    /// The combined solver work budget was reached.
    SolverLimit,
    /// An alternative could not be decided with exact arithmetic.
    Arithmetic {
        /// The rule being evaluated.
        rule: String,
        /// The profile fields involved.
        fields: Vec<String>,
    },
}

/// A checked or unresolved outcome from profile candidate search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CandidateOutcome {
    /// The original solve cannot supply a concrete candidate yet.
    Discrete(ProfileResolution),
    /// A candidate passed the caller's geometry check.
    Accepted {
        /// The checked candidate.
        resolution: ProfileResolution,
        /// Earlier geometry rejections in search order.
        rejected: Vec<GeometryRejection>,
    },
    /// Discrete feasibility was established and the candidate search stopped.
    Stopped {
        /// The solve before any candidate was excluded.
        original: ProfileResolution,
        /// Geometry rejections in search order.
        rejected: Vec<GeometryRejection>,
        /// The reason the search ended.
        reason: CandidateStop,
    },
}

impl Profile {
    /// Checks concrete scalar candidates in deterministic order.
    ///
    /// All solves share `limits` and at most `max_candidates` calls reach `check`.
    /// If the original result still needs observations, it is returned for resolution first.
    ///
    /// # Errors
    ///
    /// Returns the same profile or kernel validation errors as [`Profile::solve_constraints`].
    pub fn check_candidates(
        &self,
        target: Option<&str>,
        limits: Limits,
        max_candidates: usize,
        check: impl FnMut(&Solution) -> Result<(), GeometryRejection>,
    ) -> Result<CandidateOutcome, ProfileSolveError> {
        self.check_scoped_candidates(target, None, limits, max_candidates, check)
    }

    /// Checks scalar candidates for the fields used by one requested artifact.
    ///
    /// Profile-wide conditions and conditions scoped to this target also contribute the fields
    /// they read. A value mentioned only in an explanation retains its authored state and does
    /// not become a solver dependency. Structured fields still belong to their consuming stage.
    ///
    /// # Errors
    /// Refuses a missing required field and preserves the errors from [`Profile::check_candidates`].
    pub fn check_artifact_candidates(
        &self,
        target: &str,
        fields: &[&str],
        limits: Limits,
        max_candidates: usize,
        check: impl FnMut(&Solution) -> Result<(), GeometryRejection>,
    ) -> Result<CandidateOutcome, ProfileSolveError> {
        self.check_scoped_candidates(Some(target), Some(fields), limits, max_candidates, check)
    }

    fn check_scoped_candidates(
        &self,
        target: Option<&str>,
        fields: Option<&[&str]>,
        limits: Limits,
        max_candidates: usize,
        mut check: impl FnMut(&Solution) -> Result<(), GeometryRejection>,
    ) -> Result<CandidateOutcome, ProfileSolveError> {
        let original = self.solve_excluding(target, fields, limits, &[])?;
        match &original.outcome {
            Outcome::Satisfied(solution)
                if solution.open_facts.is_empty()
                    && original.unresolved_unbounded_fields.is_empty() => {}
            _ => return Ok(CandidateOutcome::Discrete(original)),
        }

        let mut current = original.clone();
        let mut remaining = limits.max_steps;
        let mut rejected = Vec::new();
        let mut exclusions = Vec::new();
        let reason = loop {
            let candidate = match &current.outcome {
                Outcome::Satisfied(candidate) => candidate,
                Outcome::ProvenUnsatisfiable(_) => break CandidateStop::NoAlternative,
                Outcome::Unknown { .. } => break CandidateStop::SolverLimit,
                Outcome::NumericallyFailed { rule, fields } => {
                    break CandidateStop::Arithmetic {
                        rule: rule.clone(),
                        fields: fields.clone(),
                    }
                }
            };
            if rejected.len() == max_candidates {
                break CandidateStop::AttemptLimit;
            }
            match check(candidate) {
                Ok(()) => {
                    return Ok(CandidateOutcome::Accepted {
                        resolution: current,
                        rejected,
                    })
                }
                Err(rejection) => rejected.push(rejection),
            }
            if rejected.len() == max_candidates {
                break CandidateStop::AttemptLimit;
            }
            let Some(exclusion) = exclude(candidate, rejected.len()) else {
                break CandidateStop::NoAlternative;
            };
            remaining = remaining.saturating_sub(candidate.steps);
            if remaining == 0 {
                break CandidateStop::SolverLimit;
            }
            exclusions.push(exclusion);
            current = self.solve_excluding(
                target,
                fields,
                Limits {
                    max_steps: remaining,
                },
                &exclusions,
            )?;
        };
        Ok(CandidateOutcome::Stopped {
            original,
            rejected,
            reason,
        })
    }
}

fn exclude(candidate: &Solution, index: usize) -> Option<Rule> {
    let choices: Vec<Expr> = candidate
        .selections
        .iter()
        .filter(|selection| {
            matches!(
                &selection.origin,
                Origin::Selected | Origin::PreferenceHeld | Origin::PreferenceOverridden(_)
            )
        })
        .map(|selection| Expr::Is(selection.name.clone(), selection.value.clone()))
        .collect();
    if choices.is_empty() {
        return None;
    }
    // The prefix is outside the profile file's rule ID grammar.
    Some(Rule::hard(
        &format!("$geometry-rejected-{index}"),
        vec![TemplatePart::Text(
            "An earlier candidate failed the geometry check.".to_owned(),
        )],
        Expr::Not(Box::new(Expr::All(choices))),
    ))
}
