use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{FileId, SourceRange, SymbolId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

impl Severity {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Warning => "Warning",
            Self::Error => "Error",
            Self::Critical => "Critical",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertCode {
    FileTooLarge,
    TooManyFunctions,
    FunctionTooLarge,
    ComplexityExceeded,
    ReadabilityBelowMinimum,
    CoverageBelowMinimum,
    DuplicationExceeded,
    ParseErrors,
    StructureDrift,
    DependencyDrift,
    RemovedLockedPath,
    AddedLockedPath,
    GitRegressionRisk,
    ConcurrentEdit,
    AnalysisFailure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub file_id: Option<FileId>,
    pub symbol_id: Option<SymbolId>,
    pub path: Option<PathBuf>,
    pub range: Option<SourceRange>,
    pub observed: Option<String>,
    pub expected: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub severity: Severity,
    pub code: AlertCode,
    pub title: String,
    pub message: String,
    pub evidence: Evidence,
}
