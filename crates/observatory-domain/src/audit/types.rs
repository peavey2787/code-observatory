use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionTier {
    Fast,
    Deep,
    HighAssurance,
}

impl ExecutionTier {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fast => "Tier 1 · Fast execution",
            Self::Deep => "Tier 2 · Deep analysis",
            Self::HighAssurance => "Tier 3 · High assurance",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationLevel {
    Summary,
    Core,
    Deep,
    Assurance,
}

impl PresentationLevel {
    pub const ALL: [Self; 4] = [Self::Summary, Self::Core, Self::Deep, Self::Assurance];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Summary => "Summary",
            Self::Core => "Core metrics",
            Self::Deep => "Deep analysis",
            Self::Assurance => "High assurance",
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Summary => "Health, coverage, risks, and recommended next analysis.",
            Self::Core => "Common engineering measurements and fast quality checks.",
            Self::Deep => "Architecture, semantic analysis, privacy, and supply-chain evidence.",
            Self::Assurance => "Cryptographic review, formal proofs, model checking, and safety evidence.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricState {
    Passed,
    Warning,
    Failed,
    Informational,
    Disabled,
    NotRun,
    NotApplicable,
    Unsupported,
    Blocked,
    Stale,
    Error,
}

impl MetricState {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Passed => "Passed",
            Self::Warning => "Warning",
            Self::Failed => "Failed",
            Self::Informational => "Informational",
            Self::Disabled => "Disabled",
            Self::NotRun => "Not run",
            Self::NotApplicable => "Not applicable",
            Self::Unsupported => "Unsupported",
            Self::Blocked => "Blocked",
            Self::Stale => "Stale",
            Self::Error => "Error",
        }
    }

    #[must_use]
    pub const fn completed(self) -> bool {
        matches!(
            self,
            Self::Passed | Self::Warning | Self::Failed | Self::Informational
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    ExactMeasurement,
    CompilerDerived,
    StaticAnalysis,
    Heuristic,
    ExternalTool,
    DynamicTest,
    FormalProof,
    Attestation,
    UserDeclared,
    ManualReview,
    Unavailable,
}

impl EvidenceKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ExactMeasurement => "Exact measurement",
            Self::CompilerDerived => "Compiler-derived",
            Self::StaticAnalysis => "Static analysis",
            Self::Heuristic => "Heuristic",
            Self::ExternalTool => "External tool",
            Self::DynamicTest => "Dynamic test",
            Self::FormalProof => "Formal proof",
            Self::Attestation => "Attestation",
            Self::UserDeclared => "User-declared",
            Self::ManualReview => "Manual review",
            Self::Unavailable => "Unavailable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricMaturity {
    Planned,
    Experimental,
    Heuristic,
    Stable,
    Validated,
    HighAssurance,
}

impl MetricMaturity {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::Experimental => "Experimental",
            Self::Heuristic => "Heuristic",
            Self::Stable => "Stable",
            Self::Validated => "Validated",
            Self::HighAssurance => "High assurance",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AggregationPolicy {
    Sum,
    Mean,
    WeightedMeanBySourceLines,
    Maximum,
    Percentile,
    RatioFromTotals,
    WorstChild,
    Distribution,
    GraphDerived,
    NotAggregatable,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditScopeKind {
    Snippet,
    File,
    Folder,
    SelectedNodes,
    Repository,
}

impl AuditScopeKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Snippet => "Snippet",
            Self::File => "File",
            Self::Folder => "Folder",
            Self::SelectedNodes => "Selected items",
            Self::Repository => "Repository",
        }
    }
}
