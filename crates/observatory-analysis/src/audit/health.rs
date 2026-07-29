use observatory_domain::{
    Confidence, ExecutionTier, HealthSummary, MetricDefinition, MetricResult, MetricState,
    TierScore,
};
use observatory_project_state::AuditPreferences;

pub(super) fn calculate(
    definitions: &[MetricDefinition],
    results: &[MetricResult],
    preferences: &AuditPreferences,
) -> HealthSummary {
    let mut tier_scores = Vec::new();
    for tier in [
        ExecutionTier::Fast,
        ExecutionTier::Deep,
        ExecutionTier::HighAssurance,
    ] {
        tier_scores.push(calculate_tier(
            tier,
            definitions,
            results,
            preferences,
        ));
    }
    let tier_weights = preferences.profile.tier_weights();
    let mut weighted_score = 0.0;
    let mut score_weight = 0.0;
    let mut weighted_coverage = 0.0;
    for (index, tier) in tier_scores.iter().enumerate() {
        let weight = tier_weights[index];
        weighted_coverage += tier.coverage_percent * weight;
        if let Some(score) = tier.score {
            weighted_score += score * weight;
            score_weight += weight;
        }
    }
    let score = (score_weight > 0.0).then_some(weighted_score / score_weight);
    let confidence = match weighted_coverage {
        coverage if coverage >= 90.0 => Confidence::Exact,
        coverage if coverage >= 70.0 => Confidence::High,
        coverage if coverage >= 40.0 => Confidence::Medium,
        _ => Confidence::Low,
    };
    let (blocking_metric_count, missing_required_count) = gate_counts(
        definitions,
        results,
        preferences,
    );
    HealthSummary {
        score,
        coverage_percent: weighted_coverage.clamp(0.0, 100.0),
        confidence,
        tier_scores,
        gate_blocked: blocking_metric_count > 0
            || (preferences.block_on_missing_required_metrics
                && missing_required_count > 0),
        blocking_metric_count,
        missing_required_count,
    }
}

fn gate_counts(
    definitions: &[MetricDefinition],
    results: &[MetricResult],
    preferences: &AuditPreferences,
) -> (usize, usize) {
    let mut blocking = 0;
    let mut missing = 0;
    for definition in definitions {
        if !preferences.metric_enabled(definition)
            || preferences.metric_weight(definition) <= 0.0
        {
            continue;
        }
        let Some(result) = results
            .iter()
            .find(|result| result.metric_id == definition.id)
        else {
            missing += 1;
            continue;
        };
        match result.state {
            MetricState::Failed | MetricState::Error => blocking += 1,
            MetricState::NotRun
            | MetricState::Unsupported
            | MetricState::Blocked
            | MetricState::Stale => missing += 1,
            MetricState::Passed
            | MetricState::Warning
            | MetricState::Informational
            | MetricState::Disabled
            | MetricState::NotApplicable => {}
        }
    }
    (blocking, missing)
}

fn calculate_tier(
    tier: ExecutionTier,
    definitions: &[MetricDefinition],
    results: &[MetricResult],
    preferences: &AuditPreferences,
) -> TierScore {
    let mut score_total = 0.0;
    let mut score_weight = 0.0;
    let mut completed_weight = 0.0;
    let mut applicable_weight = 0.0;
    for definition in definitions.iter().filter(|definition| definition.tier == tier) {
        if !preferences.metric_enabled(definition) {
            continue;
        }
        if definition.evidence == observatory_domain::EvidenceKind::Heuristic
            && !preferences.include_heuristics_in_health
        {
            continue;
        }
        let weight = preferences.metric_weight(definition);
        if weight <= 0.0 {
            continue;
        }
        let Some(result) = results
            .iter()
            .find(|result| result.metric_id == definition.id)
        else {
            continue;
        };
        if result.state == MetricState::NotApplicable {
            continue;
        }
        applicable_weight += weight;
        let coverage_fraction = (result.coverage_percent / 100.0).clamp(0.0, 1.0);
        if result.state.completed() {
            completed_weight += weight * coverage_fraction;
        }
        if let Some(score) = result.normalized_score {
            score_total += score * weight * coverage_fraction;
            score_weight += weight * coverage_fraction;
        }
    }
    TierScore {
        tier,
        score: (score_weight > 0.0).then_some(score_total / score_weight),
        coverage_percent: if applicable_weight > 0.0 {
            completed_weight / applicable_weight * 100.0
        } else {
            100.0
        },
        completed_weight,
        applicable_weight,
    }
}

#[cfg(test)]
mod tests {
    use observatory_domain::{
        Confidence, EvidenceKind, MetricResult, MetricState, MetricValue,
        metric_definitions,
    };
    use observatory_project_state::AuditPreferences;

    use super::calculate_tier;

    #[test]
    fn partial_metric_coverage_is_not_counted_as_complete() {
        let definition = metric_definitions()
            .into_iter()
            .find(|definition| definition.id == "complexity.maximum_nesting")
            .expect("taxonomy metric must exist");
        let result = MetricResult {
            metric_id: definition.id.to_owned(),
            state: MetricState::Passed,
            value: Some(MetricValue::Count(2)),
            normalized_score: Some(100.0),
            coverage_percent: 25.0,
            confidence: Confidence::Medium,
            evidence_kind: EvidenceKind::StaticAnalysis,
            provider: "test".to_owned(),
            explanation: String::new(),
            limitations: Vec::new(),
            findings: Vec::new(),
        };
        let preferences = AuditPreferences::default();
        let tier = calculate_tier(
            definition.tier,
            std::slice::from_ref(&definition),
            std::slice::from_ref(&result),
            &preferences,
        );
        assert_eq!(tier.coverage_percent, 25.0);
        assert_eq!(tier.score, Some(100.0));
    }
}
