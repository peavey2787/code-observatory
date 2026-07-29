mod graph_facts;
mod repository_facts;
mod results;
mod source_facts;
mod validation_facts;

use observatory_domain::{AuditScope, MetricDefinition, MetricResult, ProjectSnapshot};
use observatory_project_state::AuditPreferences;

use self::{
    graph_facts::GraphFacts,
    repository_facts::RepositoryFacts,
    source_facts::SourceFacts,
    validation_facts::ValidationFacts,
};
use super::scope::ScopeData;

pub(super) struct NativeFacts {
    source: SourceFacts,
    graph: GraphFacts,
    repository: RepositoryFacts,
    validations: ValidationFacts,
}

impl NativeFacts {
    pub(super) fn collect(
        snapshot: &ProjectSnapshot,
        scope: &AuditScope,
        data: &ScopeData<'_>,
        preferences: &AuditPreferences,
    ) -> Self {
        Self {
            source: SourceFacts::collect(snapshot, scope, data, preferences),
            graph: GraphFacts::collect(snapshot, data),
            repository: RepositoryFacts::collect(snapshot),
            validations: ValidationFacts::collect(snapshot),
        }
    }
}

pub(super) fn result(
    definition: &MetricDefinition,
    facts: &NativeFacts,
    data: &ScopeData<'_>,
) -> Option<MetricResult> {
    results::result(definition, facts, data)
}
