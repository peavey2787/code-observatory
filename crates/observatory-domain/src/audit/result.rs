use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    AuditScope, EvidenceKind, ExecutionTier, MetricMaturity, MetricState,
    PresentationLevel,
};
use crate::Confidence;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum MetricValue {
    Count(u64),
    Number(f64),
    Percent(f64),
    Ratio { numerator: u64, denominator: u64 },
    Boolean(bool),
    Text(String),
}

impl MetricValue {
    #[must_use]
    pub fn display(&self) -> String {
        match self {
            Self::Count(value) => value.to_string(),
            Self::Number(value) => format_number(*value),
            Self::Percent(value) => format!("{value:.1}%"),
            Self::Ratio {
                numerator,
                denominator,
            } => format!("{numerator} / {denominator}"),
            Self::Boolean(value) => {
                if *value { "Yes" } else { "No" }.to_owned()
            }
            Self::Text(value) => value.clone(),
        }
    }
}

fn format_number(value: f64) -> String {
    if (value - value.round()).abs() < 0.001 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditFinding {
    pub title: String,
    pub explanation: String,
    pub severity: MetricState,
    pub path: Option<PathBuf>,
    pub line: Option<usize>,
    pub remediation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricResult {
    pub metric_id: String,
    pub state: MetricState,
    pub value: Option<MetricValue>,
    pub normalized_score: Option<f64>,
    pub coverage_percent: f64,
    pub confidence: Confidence,
    pub evidence_kind: EvidenceKind,
    pub provider: String,
    pub explanation: String,
    pub limitations: Vec<String>,
    pub findings: Vec<AuditFinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierScore {
    pub tier: ExecutionTier,
    pub score: Option<f64>,
    pub coverage_percent: f64,
    pub completed_weight: f64,
    pub applicable_weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthSummary {
    pub score: Option<f64>,
    pub coverage_percent: f64,
    pub confidence: Confidence,
    pub tier_scores: Vec<TierScore>,
    pub gate_blocked: bool,
    pub blocking_metric_count: usize,
    pub missing_required_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotspotSummary {
    pub path: PathBuf,
    pub risk_score: f64,
    pub source_lines: usize,
    pub maximum_complexity: usize,
    pub duplication_percent: f32,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRunMetadata {
    pub analyzed_at: DateTime<Utc>,
    pub snapshot_captured_at: DateTime<Utc>,
    pub profile: String,
    pub git_head: Option<String>,
    pub source_root: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub run: AuditRunMetadata,
    pub scope: AuditScope,
    pub health: HealthSummary,
    pub results: Vec<MetricResult>,
    pub hotspots: Vec<HotspotSummary>,
    pub source_file_count: usize,
    pub physical_file_count: usize,
    pub presentation_levels: Vec<PresentationLevel>,
    pub maturity_floor: MetricMaturity,
}

impl AuditReport {
    #[must_use]
    pub fn result(&self, metric_id: &str) -> Option<&MetricResult> {
        self.results
            .iter()
            .find(|result| result.metric_id == metric_id)
    }
}
