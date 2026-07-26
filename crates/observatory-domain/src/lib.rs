mod alert;
mod graph;
mod metric;
mod model;

pub use alert::{Alert, AlertCode, Evidence, Severity};
pub use graph::{AffectedSurface, Confidence, ImpactItem, ReferenceEdge, ReferenceKind, TemporalCoupling};
pub use metric::{CoverageSummary, MetricSummary, RepositoryMetrics, TrendPoint};
pub use model::{
    AgentAccessMode, ChangedLineRange, FileId, FileRecord, GitChange, GitChangeKind, GitSummary, LanguageKind,
    PriorSymbolTouch, ProjectSnapshot, SourceRange, SymbolId, SymbolKind, SymbolRecord, ValidationRun,
    ValidationStatus, Visibility,
};
