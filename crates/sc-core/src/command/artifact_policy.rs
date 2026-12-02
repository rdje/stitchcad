//! Artifact uncertainty dispositions, following the release contract's policy matrix.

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
    /// Applies the stage's policy without selecting any input value.
    #[must_use]
    pub fn evaluate(stage: ArtifactStage, state: ArtifactInputState<'_>) -> Self {
        use ArtifactDisposition::{Badge, Block, Permit, Sidecar};
        let mut policy = Self {
            disposition: Permit,
            preference_badge: false,
        };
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
                    policy.disposition = policy.disposition.max(input.disposition);
                    policy.preference_badge |= input.preference_badge;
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
}
