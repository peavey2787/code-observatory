use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{FileId, SymbolId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Low,
    Medium,
    High,
    Exact,
}

impl Confidence {
    #[must_use]
    pub const fn score(self) -> f32 {
        match self {
            Self::Low => 0.25,
            Self::Medium => 0.65,
            Self::High => 0.85,
            Self::Exact => 1.0,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Exact => "exact",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceKind {
    Import,
    Call,
    Name,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceEdge {
    pub id: String,
    pub source_file: FileId,
    pub source_symbol: Option<SymbolId>,
    pub target_file: Option<FileId>,
    pub target_symbol: Option<SymbolId>,
    pub referenced_name: String,
    pub line: usize,
    pub kind: ReferenceKind,
    pub confidence: Confidence,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalCoupling {
    pub left: PathBuf,
    pub right: PathBuf,
    pub shared_commits: usize,
    pub left_commits: usize,
    pub right_commits: usize,
    pub coupling: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactItem {
    pub path: PathBuf,
    pub symbol: Option<String>,
    pub reason: String,
    pub confidence: Confidence,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AffectedSurface {
    pub changed_files: Vec<PathBuf>,
    pub public_apis: Vec<ImpactItem>,
    pub behaviors: Vec<ImpactItem>,
    pub callers: Vec<ImpactItem>,
    pub tests: Vec<ImpactItem>,
}
