use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricSummary {
    pub current: f64,
    pub previous: Option<f64>,
    pub delta: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CoverageSummary {
    pub available: bool,
    pub covered_lines: usize,
    pub instrumented_lines: usize,
    pub percent: Option<f32>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RepositoryMetrics {
    pub file_count: usize,
    pub parsed_file_count: usize,
    pub source_bytes: u64,
    pub total_lines: usize,
    pub code_lines: usize,
    pub symbol_count: usize,
    pub public_symbol_count: usize,
    pub test_count: usize,
    pub average_file_lines: f32,
    pub average_function_lines: f32,
    pub average_complexity: f32,
    pub maximum_complexity: usize,
    pub average_readability: f32,
    pub duplication_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendPoint {
    pub captured_at: DateTime<Utc>,
    pub metrics: RepositoryMetrics,
}
