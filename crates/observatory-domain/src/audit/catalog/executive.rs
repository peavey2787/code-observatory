use super::{
    AGGREGATE_SCOPES, ALL_SCOPES, AggregationPolicy, EvidenceKind, ExecutionTier, MetricDefinition,
    MetricMaturity, PresentationLevel, REPOSITORY_ONLY,
};

pub(super) fn definitions() -> Vec<MetricDefinition> {
    vec![
        metric("executive.health_index", "Observatory health index", "Coverage-aware composite health score across enabled metrics and execution tiers.", "Executive synthesis", ExecutionTier::Fast, PresentationLevel::Summary, ALL_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Stable, AggregationPolicy::Custom, true, 1.0),
        metric("executive.tier_weighting", "Tier weighting profile", "Configurable Tier 1, Tier 2, and Tier 3 contribution weights.", "Executive synthesis", ExecutionTier::Fast, PresentationLevel::Summary, REPOSITORY_ONLY, EvidenceKind::UserDeclared, MetricMaturity::Stable, AggregationPolicy::NotAggregatable, true, 0.0),
        metric("executive.quality_gates", "Automated quality gates", "Merge and release thresholds for tier and metric scores.", "Executive synthesis", ExecutionTier::Fast, PresentationLevel::Summary, REPOSITORY_ONLY, EvidenceKind::UserDeclared, MetricMaturity::Stable, AggregationPolicy::NotAggregatable, true, 0.0),
        metric("risk.hotspot_multiplier", "Hotspot risk multiplier", "Composite prioritization using blast radius, security density, complexity, and code churn.", "Risk prioritization", ExecutionTier::Deep, PresentationLevel::Summary, AGGREGATE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::Custom, true, 1.0),
        metric("risk.top_five_hotspots", "Top five hotspots", "Highest-risk files or modules ordered by the configured risk model.", "Risk prioritization", ExecutionTier::Deep, PresentationLevel::Summary, AGGREGATE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::Custom, true, 0.0),
        metric("trend.health_delta", "Health index delta", "Directional change in health between analysis baselines.", "Historical trends", ExecutionTier::Deep, PresentationLevel::Summary, REPOSITORY_ONLY, EvidenceKind::ExactMeasurement, MetricMaturity::Experimental, AggregationPolicy::NotAggregatable, true, 0.5),
        metric("trend.technical_debt", "Technical debt burnup and burndown", "Accumulated and remediated estimated debt over time.", "Historical trends", ExecutionTier::Deep, PresentationLevel::Deep, REPOSITORY_ONLY, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::NotAggregatable, false, 0.5),
        metric("trend.complexity_churn_correlation", "Complexity-to-churn correlation", "Identifies code whose complexity is increasing faster than delivery activity.", "Historical trends", ExecutionTier::Deep, PresentationLevel::Deep, REPOSITORY_ONLY, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, false, 0.5),
    ]
}

#[allow(clippy::too_many_arguments)]
const fn metric(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: &'static str,
    tier: ExecutionTier,
    presentation: PresentationLevel,
    scopes: &'static [super::AuditScopeKind],
    evidence: EvidenceKind,
    maturity: MetricMaturity,
    aggregation: AggregationPolicy,
    default_enabled: bool,
    default_weight: f64,
) -> MetricDefinition {
    MetricDefinition { id, name, description, category, tier, presentation, scopes, evidence, maturity, aggregation, default_enabled, default_weight }
}
