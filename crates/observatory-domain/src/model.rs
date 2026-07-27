use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{AffectedSurface, Alert, CoverageSummary, ReferenceEdge, RepositoryMetrics, TemporalCoupling};

pub type FileId = String;
pub type SymbolId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LanguageKind {
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Tsx,
    Go,
    Cpp,
    CSharp,
    Json,
    Toml,
    Yaml,
    Markdown,
    Shell,
    #[default]
    Other,
}

impl LanguageKind {
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Tsx => "TSX",
            Self::Go => "Go",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::Json => "JSON",
            Self::Toml => "TOML",
            Self::Yaml => "YAML",
            Self::Markdown => "Markdown",
            Self::Shell => "Shell",
            Self::Other => "Other",
        }
    }

    #[must_use]
    pub const fn is_parsed(self) -> bool {
        matches!(
            self,
            Self::Rust
                | Self::Python
                | Self::JavaScript
                | Self::TypeScript
                | Self::Tsx
                | Self::Go
                | Self::Cpp
                | Self::CSharp
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SymbolKind {
    Function,
    Method,
    Class,
    Struct,
    Interface,
    Trait,
    Enum,
    Module,
    Constant,
    TypeAlias,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Protected,
    Internal,
    Private,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SourceRange {
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolRecord {
    pub id: SymbolId,
    pub file_id: FileId,
    pub name: String,
    pub qualified_name: String,
    pub kind: SymbolKind,
    pub visibility: Visibility,
    pub range: SourceRange,
    pub signature: String,
    pub line_count: usize,
    pub complexity: usize,
    pub is_test: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectEntryKind {
    Directory,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectEntry {
    pub relative_path: PathBuf,
    pub kind: ProjectEntryKind,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub id: FileId,
    pub relative_path: PathBuf,
    pub language: LanguageKind,
    pub size_bytes: u64,
    pub total_lines: usize,
    pub code_lines: usize,
    pub blank_lines: usize,
    pub comment_lines: usize,
    pub function_count: usize,
    pub complexity: usize,
    pub maximum_function_complexity: usize,
    pub readability_score: f32,
    pub duplication_percent: f32,
    pub coverage_percent: Option<f32>,
    pub parse_error_count: usize,
    pub content_hash: String,
    pub modified_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
    Untracked,
    Conflicted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedLineRange {
    pub start_line: usize,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitChange {
    pub path: PathBuf,
    pub old_path: Option<PathBuf>,
    pub kind: GitChangeKind,
    pub staged: bool,
    pub additions: usize,
    pub deletions: usize,
    pub changed_ranges: Vec<ChangedLineRange>,
    pub removed_ranges: Vec<ChangedLineRange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorSymbolTouch {
    pub path: PathBuf,
    pub name: String,
    pub kind: SymbolKind,
    pub visibility: Visibility,
    pub range: SourceRange,
    pub is_test: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitSummary {
    pub available: bool,
    pub branch: Option<String>,
    pub head: Option<String>,
    pub dirty: bool,
    pub changes: Vec<GitChange>,
    pub prior_symbols_touched: Vec<PriorSymbolTouch>,
    pub diff: String,
    pub recent_commit_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus {
    Passed,
    Failed,
    TimedOut,
    Unavailable,
}

impl ValidationStatus {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::TimedOut => "timed out",
            Self::Unavailable => "unavailable",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRun {
    pub name: String,
    pub status: ValidationStatus,
    pub exit_code: Option<i32>,
    pub duration_ms: u128,
    pub output: String,
    pub finished_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AgentAccessMode {
    #[default]
    ObserveOnly,
    Cooperative,
    Locked,
}

impl AgentAccessMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ObserveOnly => "Observe only",
            Self::Cooperative => "Cooperative writes",
            Self::Locked => "Locked",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSnapshot {
    pub root: PathBuf,
    pub captured_at: DateTime<Utc>,
    pub scan_duration_ms: u128,
    pub project_entries: Vec<ProjectEntry>,
    pub files: Vec<FileRecord>,
    pub symbols: Vec<SymbolRecord>,
    pub references: Vec<ReferenceEdge>,
    pub temporal_coupling: Vec<TemporalCoupling>,
    pub metrics: RepositoryMetrics,
    pub trends: Vec<crate::TrendPoint>,
    pub coverage: CoverageSummary,
    pub git: GitSummary,
    pub affected: AffectedSurface,
    pub validation_runs: Vec<ValidationRun>,
    pub alerts: Vec<Alert>,
    pub agent_access: AgentAccessMode,
}

impl ProjectSnapshot {
    #[must_use]
    pub fn file(&self, id: &str) -> Option<&FileRecord> {
        self.files.iter().find(|file| file.id == id)
    }

    #[must_use]
    pub fn symbols_in_file(&self, id: &str) -> Vec<&SymbolRecord> {
        self.symbols.iter().filter(|symbol| symbol.file_id == id).collect()
    }
}
