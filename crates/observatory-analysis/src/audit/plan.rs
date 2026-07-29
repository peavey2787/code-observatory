use std::collections::BTreeMap;

use observatory_domain::{
    AuditScopeKind, EvidenceKind, ExecutionTier, MetricDefinition, metric_definitions,
};
use observatory_project_state::AuditPreferences;

#[derive(Debug, Clone)]
pub struct AuditExecutionPlan {
    pub scope: AuditScopeKind,
    pub stages: Vec<AuditStage>,
    pub enabled_metric_count: usize,
    pub evidence_dependent_metric_count: usize,
}

#[derive(Debug, Clone)]
pub struct AuditStage {
    pub tier: ExecutionTier,
    pub evidence_kind: EvidenceKind,
    pub metric_ids: Vec<String>,
}

#[must_use]
pub fn plan_analysis(
    scope: AuditScopeKind,
    preferences: &AuditPreferences,
) -> AuditExecutionPlan {
    let definitions = metric_definitions();
    let mut grouped = BTreeMap::<(u8, u8), Vec<&MetricDefinition>>::new();
    let mut enabled_metric_count = 0;
    let mut evidence_dependent_metric_count = 0;
    for definition in definitions
        .iter()
        .filter(|definition| definition.supports(scope))
        .filter(|definition| preferences.metric_enabled(definition))
    {
        enabled_metric_count += 1;
        if matches!(
            definition.evidence,
            EvidenceKind::ExternalTool
                | EvidenceKind::DynamicTest
                | EvidenceKind::FormalProof
                | EvidenceKind::Attestation
                | EvidenceKind::ManualReview
        ) {
            evidence_dependent_metric_count += 1;
        }
        grouped
            .entry((tier_rank(definition.tier), evidence_rank(definition.evidence)))
            .or_default()
            .push(definition);
    }
    let stages = grouped
        .into_values()
        .filter_map(|definitions| {
            let first = definitions.first()?;
            Some(AuditStage {
                tier: first.tier,
                evidence_kind: first.evidence,
                metric_ids: definitions
                    .iter()
                    .map(|definition| definition.id.to_owned())
                    .collect(),
            })
        })
        .collect();
    AuditExecutionPlan {
        scope,
        stages,
        enabled_metric_count,
        evidence_dependent_metric_count,
    }
}

const fn tier_rank(tier: ExecutionTier) -> u8 {
    match tier {
        ExecutionTier::Fast => 0,
        ExecutionTier::Deep => 1,
        ExecutionTier::HighAssurance => 2,
    }
}

const fn evidence_rank(evidence: EvidenceKind) -> u8 {
    match evidence {
        EvidenceKind::ExactMeasurement => 0,
        EvidenceKind::CompilerDerived => 1,
        EvidenceKind::StaticAnalysis => 2,
        EvidenceKind::Heuristic => 3,
        EvidenceKind::ExternalTool => 4,
        EvidenceKind::DynamicTest => 5,
        EvidenceKind::FormalProof => 6,
        EvidenceKind::Attestation => 7,
        EvidenceKind::UserDeclared => 8,
        EvidenceKind::ManualReview => 9,
        EvidenceKind::Unavailable => 10,
    }
}
