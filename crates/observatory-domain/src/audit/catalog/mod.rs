mod executive;
mod tier1;
mod tier2;
mod tier3;

use super::{
    AggregationPolicy, AuditScopeKind, EvidenceKind, ExecutionTier, MetricMaturity,
    PresentationLevel,
};

#[derive(Debug, Clone)]
pub struct MetricDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub tier: ExecutionTier,
    pub presentation: PresentationLevel,
    pub scopes: &'static [AuditScopeKind],
    pub evidence: EvidenceKind,
    pub maturity: MetricMaturity,
    pub aggregation: AggregationPolicy,
    pub default_enabled: bool,
    pub default_weight: f64,
}

impl MetricDefinition {
    #[must_use]
    pub fn supports(&self, scope: AuditScopeKind) -> bool {
        self.scopes.contains(&scope)
    }
}

pub const ALL_SCOPES: &[AuditScopeKind] = &[
    AuditScopeKind::Snippet,
    AuditScopeKind::File,
    AuditScopeKind::Folder,
    AuditScopeKind::SelectedNodes,
    AuditScopeKind::Repository,
];
pub const CODE_SCOPES: &[AuditScopeKind] = &[
    AuditScopeKind::Snippet,
    AuditScopeKind::File,
    AuditScopeKind::Folder,
    AuditScopeKind::SelectedNodes,
    AuditScopeKind::Repository,
];
pub const FILE_UP_SCOPES: &[AuditScopeKind] = &[
    AuditScopeKind::File,
    AuditScopeKind::Folder,
    AuditScopeKind::SelectedNodes,
    AuditScopeKind::Repository,
];
pub const AGGREGATE_SCOPES: &[AuditScopeKind] = &[
    AuditScopeKind::Folder,
    AuditScopeKind::SelectedNodes,
    AuditScopeKind::Repository,
];
pub const REPOSITORY_ONLY: &[AuditScopeKind] = &[AuditScopeKind::Repository];

#[must_use]
pub fn metric_definitions() -> Vec<MetricDefinition> {
    let mut definitions = Vec::new();
    definitions.extend(executive::definitions());
    definitions.extend(tier1::definitions());
    definitions.extend(tier2::definitions());
    definitions.extend(tier3::definitions());
    definitions
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::metric_definitions;

    #[test]
    fn taxonomy_metric_ids_are_unique_and_comprehensive() {
        let definitions = metric_definitions();
        let ids = definitions
            .iter()
            .map(|definition| definition.id)
            .collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), definitions.len());
        assert!(definitions.len() >= 100);
        assert!(ids.contains("size.physical_loc"));
        assert!(ids.contains("privacy.non_interference"));
        assert!(ids.contains("assurance.undefined_behavior_freedom"));
        assert!(ids.contains("crypto.secret_dependent_branching"));
    }
}
