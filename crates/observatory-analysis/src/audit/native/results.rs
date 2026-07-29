mod assurance;
mod engineering;
mod validation;

use observatory_domain::{
    Confidence, EvidenceKind, MetricDefinition, MetricResult, MetricState, MetricValue,
    SymbolKind,
};

use super::{NativeFacts, source_facts::SourceFacts};
use crate::audit::scope::ScopeData;

pub(super) fn result(
    definition: &MetricDefinition,
    facts: &NativeFacts,
    data: &ScopeData<'_>,
) -> Option<MetricResult> {
    let context = ResultContext {
        definition,
        facts,
        source_lines: source_lines(data),
        function_count: function_count(data),
        public_symbol_count: data
            .symbols
            .iter()
            .filter(|symbol| symbol.visibility == observatory_domain::Visibility::Public)
            .count(),
    };
    let result = validation::result(&context)
        .or_else(|| engineering::result(&context))
        .or_else(|| assurance::result(&context))?;
    (result.coverage_percent > 0.0).then_some(result)
}

pub(super) struct ResultContext<'a> {
    pub definition: &'a MetricDefinition,
    pub facts: &'a NativeFacts,
    pub source_lines: usize,
    pub function_count: usize,
    pub public_symbol_count: usize,
}

impl ResultContext<'_> {
    pub fn source(&self) -> &SourceFacts {
        &self.facts.source
    }
}

pub(super) fn scored_count(
    definition: &MetricDefinition,
    count: usize,
    score: f64,
    confidence: Confidence,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    base_result(
        definition,
        MetricValue::Count(count as u64),
        Some(score),
        confidence,
        provider,
        source,
    )
}

pub(super) fn informational_count(
    definition: &MetricDefinition,
    count: usize,
    confidence: Confidence,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    base_result(
        definition,
        MetricValue::Count(count as u64),
        None,
        confidence,
        provider,
        source,
    )
}

pub(super) fn informational_number(
    definition: &MetricDefinition,
    number: f64,
    confidence: Confidence,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    base_result(
        definition,
        MetricValue::Number(number),
        None,
        confidence,
        provider,
        source,
    )
}

pub(super) fn informational_percent(
    definition: &MetricDefinition,
    percent: f64,
    confidence: Confidence,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    base_result(
        definition,
        MetricValue::Percent(percent.clamp(0.0, 100.0)),
        None,
        confidence,
        provider,
        source,
    )
}

pub(super) fn informational_text(
    definition: &MetricDefinition,
    text: String,
    confidence: Confidence,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    base_result(
        definition,
        MetricValue::Text(text),
        None,
        confidence,
        provider,
        source,
    )
}

pub(super) fn percent_result(
    definition: &MetricDefinition,
    percent: f64,
    score: f64,
    confidence: Confidence,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    base_result(
        definition,
        MetricValue::Percent(percent.clamp(0.0, 100.0)),
        Some(score.clamp(0.0, 100.0)),
        confidence,
        provider,
        source,
    )
}

pub(super) fn density_result(
    definition: &MetricDefinition,
    count: usize,
    source_lines: usize,
    healthy_per_thousand: f64,
    critical_per_thousand: f64,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    let density = per_thousand(count, source_lines);
    let score = lower_is_better(density, healthy_per_thousand, critical_per_thousand);
    base_result(
        definition,
        MetricValue::Number(density),
        Some(score),
        Confidence::Medium,
        provider,
        source,
    )
}

pub(super) fn not_applicable(
    definition: &MetricDefinition,
    explanation: &str,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    MetricResult {
        metric_id: definition.id.to_owned(),
        state: MetricState::NotApplicable,
        value: None,
        normalized_score: None,
        coverage_percent: 100.0,
        confidence: Confidence::Low,
        evidence_kind: definition.evidence,
        provider: provider.to_owned(),
        explanation: explanation.to_owned(),
        limitations: source_limitations(source),
        findings: Vec::new(),
    }
}

pub(super) fn base_result(
    definition: &MetricDefinition,
    value: MetricValue,
    score: Option<f64>,
    confidence: Confidence,
    provider: &str,
    source: &SourceFacts,
) -> MetricResult {
    MetricResult {
        metric_id: definition.id.to_owned(),
        state: if score.is_some() {
            MetricState::Passed
        } else {
            MetricState::Informational
        },
        value: Some(value),
        normalized_score: score,
        coverage_percent: source.coverage_percent(),
        confidence,
        evidence_kind: definition.evidence,
        provider: provider.to_owned(),
        explanation: definition.description.to_owned(),
        limitations: source_limitations(source),
        findings: Vec::new(),
    }
}

pub(super) fn source_limitations(source: &SourceFacts) -> Vec<String> {
    let mut limitations = vec![format!(
        "Bounded lexical provider scanned {} readable source file(s), totaling {:.1} MiB.",
        source.files_read,
        source.bytes_read as f64 / (1024.0 * 1024.0),
    )];
    if source.files_skipped_by_budget > 0 {
        limitations.push(format!(
            "{} source file(s) were deferred by the interactive scan budget; run a deep provider for complete lexical coverage.",
            source.files_skipped_by_budget,
        ));
    }
    if source.read_failures > 0 {
        limitations.push(format!(
            "{} source file(s) could not be read and were excluded.",
            source.read_failures,
        ));
    }
    limitations
}

pub(super) fn full_coverage(mut result: MetricResult) -> MetricResult {
    result.coverage_percent = 100.0;
    result
}

pub(super) fn observed_evidence(
    mut result: MetricResult,
    evidence_kind: EvidenceKind,
    confidence: Confidence,
) -> MetricResult {
    result.evidence_kind = evidence_kind;
    result.confidence = confidence;
    result
}

pub(super) fn ratio(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator as f64 / denominator as f64 * 100.0
    }
}

pub(super) fn per_thousand(count: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        count as f64 / denominator as f64 * 1_000.0
    }
}

pub(super) fn lower_is_better(value: f64, healthy: f64, critical: f64) -> f64 {
    if critical <= healthy {
        return if value <= healthy { 100.0 } else { 0.0 };
    }
    if value <= healthy {
        100.0
    } else if value >= critical {
        0.0
    } else {
        100.0 - (value - healthy) / (critical - healthy) * 100.0
    }
}

pub(super) fn balance_score(value: f64, preferred: f64) -> f64 {
    (100.0 - (value - preferred).abs() * 1.5).clamp(0.0, 100.0)
}

fn source_lines(data: &ScopeData<'_>) -> usize {
    data.snippet.as_ref().map_or_else(
        || data.files.iter().map(|file| file.code_lines).sum(),
        |stats| stats.code_lines,
    )
}

fn function_count(data: &ScopeData<'_>) -> usize {
    data.symbols
        .iter()
        .filter(|symbol| matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method))
        .count()
}
