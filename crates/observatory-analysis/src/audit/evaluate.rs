use observatory_domain::{
    AuditScope, Confidence, EvidenceKind, MetricDefinition, MetricResult, MetricState,
    MetricValue, ProjectSnapshot, SymbolKind, Visibility,
};
use observatory_project_state::AuditPreferences;

use super::{native, native::NativeFacts, scope::ScopeData};

pub(super) fn evaluate_all(
    snapshot: &ProjectSnapshot,
    scope: &AuditScope,
    data: &ScopeData<'_>,
    definitions: &[MetricDefinition],
    preferences: &AuditPreferences,
) -> Vec<MetricResult> {
    let native_facts = NativeFacts::collect(snapshot, scope, data, preferences);
    definitions
        .iter()
        .map(|definition| {
            evaluate(
                snapshot,
                scope,
                data,
                definition,
                preferences,
                &native_facts,
            )
        })
        .collect()
}

fn evaluate(
    snapshot: &ProjectSnapshot,
    scope: &AuditScope,
    data: &ScopeData<'_>,
    definition: &MetricDefinition,
    preferences: &AuditPreferences,
    native_facts: &NativeFacts,
) -> MetricResult {
    if !definition.supports(scope.kind()) {
        return unavailable(definition, MetricState::NotApplicable, "This metric does not apply to the selected scope.");
    }
    if !preferences.metric_enabled(definition) {
        return unavailable(definition, MetricState::Disabled, "Disabled by the active metric profile or an explicit override.");
    }
    let measured = measured_result(snapshot, data, definition, native_facts);
    let mut result = measured.unwrap_or_else(|| {
        unavailable(
            definition,
            MetricState::NotRun,
            provider_requirement(definition.evidence),
        )
    });
    if let Some(score) = result.normalized_score {
        let (warning, failure) = preferences.thresholds(definition);
        result.state = if score < failure {
            MetricState::Failed
        } else if score < warning {
            MetricState::Warning
        } else {
            MetricState::Passed
        };
    }
    result
}

fn measured_result(
    snapshot: &ProjectSnapshot,
    data: &ScopeData<'_>,
    definition: &MetricDefinition,
    native_facts: &NativeFacts,
) -> Option<MetricResult> {
    if let Some(result) = native::result(definition, native_facts, data) {
        return Some(result);
    }
    let totals = Totals::from_data(data);
    match definition.id {
        "executive.tier_weighting" => Some(value(
            definition,
            MetricValue::Text("Weights are resolved from the active audit profile.".to_owned()),
            None,
            Confidence::Exact,
            "Profile resolver",
        )),
        "executive.quality_gates" => Some(value(
            definition,
            MetricValue::Text("Per-metric warning and failure thresholds are configurable.".to_owned()),
            None,
            Confidence::Exact,
            "Project audit settings",
        )),
        "size.physical_loc" => Some(count(definition, totals.total_lines, "Scope inventory")),
        "size.source_loc" => Some(count(definition, totals.code_lines, "Source index")),
        "size.comment_lines" => Some(count(definition, totals.comment_lines, "Source index")),
        "size.blank_lines" => Some(count(definition, totals.blank_lines, "Source index")),
        "size.comment_to_code_ratio" => Some(value(
            definition,
            MetricValue::Percent(percent(totals.comment_lines, totals.code_lines)),
            Some(ratio_score(totals.comment_lines, totals.code_lines, 0.05, 0.35)),
            Confidence::High,
            "Scope aggregation",
        )),
        "size.file_count" => Some(count(definition, data.physical_file_count, "Physical project inventory")),
        "size.type_count" => Some(count(definition, totals.type_count, "Language symbol index")),
        "size.function_count" => Some(count(definition, totals.function_count, "Language symbol index")),
        "size.average_method_length" => Some(value(
            definition,
            MetricValue::Number(totals.average_function_lines),
            Some(lower_is_better(totals.average_function_lines, 30.0, 120.0)),
            Confidence::High,
            "Language symbol index",
        )),
        "size.maximum_method_length" => Some(value(
            definition,
            MetricValue::Count(totals.maximum_function_lines as u64),
            Some(lower_is_better(totals.maximum_function_lines as f64, 60.0, 240.0)),
            Confidence::High,
            "Language symbol index",
        )),
        "complexity.cyclomatic" => Some(value(
            definition,
            MetricValue::Text(format!(
                "average {:.2} · maximum {}",
                totals.average_complexity, totals.maximum_complexity
            )),
            Some(lower_is_better(totals.maximum_complexity as f64, 10.0, 40.0)),
            Confidence::High,
            "Language syntax analysis",
        )),
        "maintainability.index" => {
            let score = maintainability_score(&totals);
            Some(value(definition, MetricValue::Percent(score), Some(score), Confidence::Medium, "Code Observatory composite"))
        }
        "duplication.lines_ratio" | "duplication.type1" => Some(value(
            definition,
            MetricValue::Percent(totals.duplication_percent),
            Some((100.0 - totals.duplication_percent).clamp(0.0, 100.0)),
            Confidence::High,
            "Clone fingerprint analysis",
        )),
        "architecture.public_api_surface" => Some(value(
            definition,
            MetricValue::Ratio {
                numerator: totals.public_symbol_count as u64,
                denominator: totals.symbol_count as u64,
            },
            None,
            Confidence::High,
            "Language symbol index",
        )),
        "testing.property_oracles" => {
            let fuzz_runs = snapshot
                .validation_runs
                .iter()
                .filter(|run| run.name.to_ascii_lowercase().contains("fuzz"))
                .count();
            Some(value(definition, MetricValue::Count(fuzz_runs as u64), None, Confidence::Exact, "Validation receipts"))
        }
        "hygiene.configuration_drift" => Some(configuration_drift(snapshot, definition)),
        _ => None,
    }
}

struct Totals {
    total_lines: usize,
    code_lines: usize,
    comment_lines: usize,
    blank_lines: usize,
    symbol_count: usize,
    public_symbol_count: usize,
    type_count: usize,
    function_count: usize,
    average_function_lines: f64,
    maximum_function_lines: usize,
    average_complexity: f64,
    maximum_complexity: usize,
    average_readability: f64,
    duplication_percent: f64,
}

impl Totals {
    fn from_data(data: &ScopeData<'_>) -> Self {
        if let Some(snippet) = &data.snippet {
            return Self {
                total_lines: snippet.total_lines,
                code_lines: snippet.code_lines,
                comment_lines: snippet.comment_lines,
                blank_lines: snippet.blank_lines,
                symbol_count: 0,
                public_symbol_count: 0,
                type_count: 0,
                function_count: 0,
                average_function_lines: 0.0,
                maximum_function_lines: 0,
                average_complexity: 0.0,
                maximum_complexity: 0,
                average_readability: 100.0,
                duplication_percent: 0.0,
            };
        }
        let function_symbols = data
            .symbols
            .iter()
            .filter(|symbol| matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method))
            .copied()
            .collect::<Vec<_>>();
        let code_lines = data.files.iter().map(|file| file.code_lines).sum::<usize>();
        let duplicated_lines = data
            .files
            .iter()
            .map(|file| f64::from(file.duplication_percent) * file.code_lines as f64 / 100.0)
            .sum::<f64>();
        Self {
            total_lines: data.files.iter().map(|file| file.total_lines).sum(),
            code_lines,
            comment_lines: data.files.iter().map(|file| file.comment_lines).sum(),
            blank_lines: data.files.iter().map(|file| file.blank_lines).sum(),
            symbol_count: data.symbols.len(),
            public_symbol_count: data.symbols.iter().filter(|symbol| symbol.visibility == Visibility::Public).count(),
            type_count: data.symbols.iter().filter(|symbol| matches!(symbol.kind, SymbolKind::Class | SymbolKind::Struct | SymbolKind::Interface | SymbolKind::Trait | SymbolKind::Enum | SymbolKind::TypeAlias)).count(),
            function_count: function_symbols.len(),
            average_function_lines: mean(function_symbols.iter().map(|symbol| symbol.line_count as f64)),
            maximum_function_lines: function_symbols.iter().map(|symbol| symbol.line_count).max().unwrap_or(0),
            average_complexity: mean(function_symbols.iter().map(|symbol| symbol.complexity as f64)),
            maximum_complexity: function_symbols.iter().map(|symbol| symbol.complexity).max().unwrap_or(0),
            average_readability: mean(data.files.iter().map(|file| f64::from(file.readability_score))),
            duplication_percent: if code_lines == 0 { 0.0 } else { duplicated_lines / code_lines as f64 * 100.0 },
        }
    }
}

fn count(definition: &MetricDefinition, count: usize, provider: &str) -> MetricResult {
    value(definition, MetricValue::Count(count as u64), None, Confidence::Exact, provider)
}

fn value(
    definition: &MetricDefinition,
    metric_value: MetricValue,
    normalized_score: Option<f64>,
    confidence: Confidence,
    provider: &str,
) -> MetricResult {
    MetricResult {
        metric_id: definition.id.to_owned(),
        state: if normalized_score.is_some() { MetricState::Passed } else { MetricState::Informational },
        value: Some(metric_value),
        normalized_score,
        coverage_percent: 100.0,
        confidence,
        evidence_kind: definition.evidence,
        provider: provider.to_owned(),
        explanation: definition.description.to_owned(),
        limitations: Vec::new(),
        findings: Vec::new(),
    }
}

fn unavailable(definition: &MetricDefinition, state: MetricState, explanation: &str) -> MetricResult {
    MetricResult {
        metric_id: definition.id.to_owned(),
        state,
        value: None,
        normalized_score: None,
        coverage_percent: if state == MetricState::NotApplicable { 100.0 } else { 0.0 },
        confidence: Confidence::Low,
        evidence_kind: EvidenceKind::Unavailable,
        provider: "No completed provider".to_owned(),
        explanation: explanation.to_owned(),
        limitations: vec![definition.description.to_owned()],
        findings: Vec::new(),
    }
}

fn provider_requirement(evidence: EvidenceKind) -> &'static str {
    match evidence {
        EvidenceKind::ExternalTool => "An external-tool adapter is required and has not produced evidence for this scope.",
        EvidenceKind::DynamicTest => "A dynamic test or repeated execution provider has not produced evidence for this scope.",
        EvidenceKind::FormalProof => "No source-bound formal proof receipt is available for this scope.",
        EvidenceKind::Attestation => "No source-bound attestation is available for this scope.",
        EvidenceKind::ManualReview => "This metric requires an explicit expert review record.",
        _ => "The metric is registered, but its provider has not produced a result for this scope.",
    }
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let values = values.collect::<Vec<_>>();
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

fn percent(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 { 0.0 } else { numerator as f64 / denominator as f64 * 100.0 }
}

fn lower_is_better(value: f64, healthy: f64, critical: f64) -> f64 {
    if value <= healthy { 100.0 } else if value >= critical { 0.0 } else { 100.0 - (value - healthy) / (critical - healthy) * 100.0 }
}

fn ratio_score(numerator: usize, denominator: usize, healthy_minimum: f64, excessive: f64) -> f64 {
    if denominator == 0 { return 100.0; }
    let ratio = numerator as f64 / denominator as f64;
    if ratio < healthy_minimum { (ratio / healthy_minimum * 100.0).clamp(0.0, 100.0) }
    else if ratio <= excessive { 100.0 }
    else { (100.0 - (ratio - excessive) * 200.0).clamp(0.0, 100.0) }
}

fn maintainability_score(totals: &Totals) -> f64 {
    let complexity = lower_is_better(totals.maximum_complexity as f64, 10.0, 50.0);
    let file_size = lower_is_better(totals.total_lines as f64 / 1.0_f64.max(totals.function_count as f64), 80.0, 400.0);
    (totals.average_readability * 0.45 + complexity * 0.35 + file_size * 0.20).clamp(0.0, 100.0)
}

fn configuration_drift(snapshot: &ProjectSnapshot, definition: &MetricDefinition) -> MetricResult {
    let has_cargo = snapshot.project_entries.iter().any(|entry| entry.relative_path == std::path::Path::new("Cargo.toml"));
    let has_toolchain = snapshot.project_entries.iter().any(|entry| entry.relative_path == std::path::Path::new("rust-toolchain.toml"));
    let drift = usize::from(has_cargo && !has_toolchain);
    let score = if drift == 0 { 100.0 } else { 65.0 };
    value(definition, MetricValue::Count(drift as u64), Some(score), Confidence::Medium, "Project configuration inventory")
}
