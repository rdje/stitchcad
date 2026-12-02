//! Artifact uncertainty dispositions, following the release contract's policy matrix.
use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

/// The artifact's intended use, which selects a policy column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactStage {
    /// A preview for inspection, such as a PDF proof.
    Preview,
    /// A draft interchange or plotter artifact.
    Draft,
    /// A candidate for the production release workflow.
    Production,
}

/// What an unresolved input changes in the requested artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactImpact {
    /// Output units or a conversion.
    Units,
    /// Seam allowance ownership or width.
    Allowance,
    /// Notch shape, dimensions or encoding.
    Notch,
    /// A body measurement or ease.
    Measurement,
    /// A material property such as shrinkage or nap.
    Material,
    /// A grade rule or size designation.
    Grade,
    /// A cosmetic label.
    Label,
    /// A closure or notion count.
    Closure,
}

/// The strictness of handling an artifact dependency, from permit to block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArtifactDisposition {
    /// The value is available for use.
    Permit,
    /// The artifact and manifest carry the uncertainty.
    Badge,
    /// A companion record carries the uncertainty and its effect.
    Sidecar,
    /// The artifact must wait for resolution or an authorized disposition.
    Block,
}

impl ArtifactDisposition {
    /// The stable spelling used in the release contract.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Permit => "permit",
            Self::Badge => "badge",
            Self::Sidecar => "sidecar",
            Self::Block => "block",
        }
    }
}

/// The relevant state of one input to an artifact after its dependencies are identified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactInputState<'a> {
    /// A resolved known value.
    Known,
    /// A recorded assumption.
    Assumed,
    /// An authored preference and its provenance.
    Preference,
    /// An unresolved value in one row of the policy matrix.
    Unknown(ArtifactImpact),
    /// A derived value whose inputs already have policy decisions for this artifact.
    Derived(&'a [ArtifactPolicy]),
}

/// The disposition and any preference provenance to show for one artifact dependency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtifactPolicy {
    disposition: ArtifactDisposition,
    preference_badge: bool,
}

impl ArtifactPolicy {
    /// Blocks a request whose format requires an input that has no resolved value.
    #[must_use]
    pub const fn requires_resolution() -> Self {
        Self {
            disposition: ArtifactDisposition::Block,
            preference_badge: false,
        }
    }

    /// Applies the stage's policy without selecting any input value.
    #[must_use]
    pub fn evaluate(stage: ArtifactStage, state: ArtifactInputState<'_>) -> Self {
        use ArtifactDisposition::{Badge, Block, Sidecar};
        let mut policy = Self::permit();
        match state {
            ArtifactInputState::Known => {}
            ArtifactInputState::Assumed => policy.disposition = Badge,
            ArtifactInputState::Preference => policy.preference_badge = true,
            ArtifactInputState::Unknown(impact) => {
                policy.disposition = match impact {
                    ArtifactImpact::Units => Block,
                    ArtifactImpact::Material | ArtifactImpact::Label => match stage {
                        ArtifactStage::Preview | ArtifactStage::Draft => Badge,
                        ArtifactStage::Production => Block,
                    },
                    ArtifactImpact::Allowance
                    | ArtifactImpact::Notch
                    | ArtifactImpact::Measurement
                    | ArtifactImpact::Grade
                    | ArtifactImpact::Closure => match stage {
                        ArtifactStage::Preview => Badge,
                        ArtifactStage::Draft => Sidecar,
                        ArtifactStage::Production => Block,
                    },
                };
            }
            ArtifactInputState::Derived(inputs) => {
                for input in inputs {
                    policy.include(*input);
                }
            }
        }
        policy
    }

    /// What the artifact must do with this value's uncertainty.
    #[must_use]
    pub const fn disposition(self) -> ArtifactDisposition {
        self.disposition
    }

    /// Whether a contributing preference's provenance must remain visible.
    #[must_use]
    pub const fn preference_badge(self) -> bool {
        self.preference_badge
    }

    fn permit() -> Self {
        Self {
            disposition: ArtifactDisposition::Permit,
            preference_badge: false,
        }
    }

    fn include(&mut self, input: Self) {
        self.disposition = self.disposition.max(input.disposition);
        self.preference_badge |= input.preference_badge;
    }
}

/// One dependency as found by a specific artifact request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtifactDependency<Key> {
    /// An input with a policy evaluated for the requested artifact stage.
    Input(ArtifactPolicy),
    /// A derived value and the exact inputs used by its formula.
    Derived(Vec<Key>),
}

/// Why an artifact's dependency closure cannot be evaluated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtifactDependencyError<Key> {
    /// A root or an input could not be resolved.
    Missing(Key),
    /// A derived value was encountered again before its inputs finished.
    Cycle(Key),
}

impl<Key: fmt::Display> fmt::Display for ArtifactDependencyError<Key> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(key) => write!(formatter, "no artifact dependency is named {key}"),
            Self::Cycle(key) => write!(formatter, "artifact dependencies form a cycle at {key}"),
        }
    }
}

impl<Key: fmt::Debug + fmt::Display> std::error::Error for ArtifactDependencyError<Key> {}

/// Evaluates the inputs reachable from one requested artifact's roots.
///
/// The resolver provides actual inputs in this artifact's context. Each reachable key is
/// resolved once. The result retains each dependency and its policy in key order.
///
/// # Errors
/// Reports an unresolved key or a cycle within the requested closure.
pub fn evaluate_artifact_dependencies<Key: Ord + Clone>(
    roots: &[Key],
    mut resolve: impl FnMut(&Key) -> Option<ArtifactDependency<Key>>,
) -> Result<BTreeMap<Key, ArtifactPolicy>, ArtifactDependencyError<Key>> {
    enum Work<Key> {
        Visit(Key),
        Finish(Key, Vec<Key>),
    }

    let mut pending: Vec<_> = roots.iter().rev().cloned().map(Work::Visit).collect();
    let mut active = BTreeSet::new();
    let mut policies = BTreeMap::new();
    while let Some(step) = pending.pop() {
        let (key, policy) = match step {
            Work::Visit(key) => {
                if policies.contains_key(&key) {
                    continue;
                }
                if !active.insert(key.clone()) {
                    return Err(ArtifactDependencyError::Cycle(key));
                }
                match resolve(&key) {
                    Some(ArtifactDependency::Input(policy)) => (key, policy),
                    Some(ArtifactDependency::Derived(inputs)) => {
                        // The parent finishes after every input on this stack.
                        let before_inputs = pending.len();
                        pending.extend(inputs.iter().rev().cloned().map(Work::Visit));
                        pending.insert(before_inputs, Work::Finish(key, inputs));
                        continue;
                    }
                    None => return Err(ArtifactDependencyError::Missing(key)),
                }
            }
            Work::Finish(key, inputs) => {
                let mut policy = ArtifactPolicy::permit();
                for input in inputs {
                    let Some(resolved) = policies.get(&input) else {
                        return Err(ArtifactDependencyError::Missing(input));
                    };
                    policy.include(*resolved);
                }
                (key, policy)
            }
        };
        active.remove(&key);
        policies.insert(key, policy);
    }
    Ok(policies)
}
