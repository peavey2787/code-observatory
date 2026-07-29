mod graph_facts;
mod repository_facts;
mod results;
mod source_facts;
mod validation_facts;

use observatory_domain::{AuditScope, ProjectSnapshot};
use observatory_project_state::AuditPreferences;

use super::scope::ScopeData;

pub(super) use graph_facts::GraphFacts;
pub(super) use repository_facts::RepositoryFacts;
pub(super) use source_facts::SourceFacts;
pub(super) use validation_facts::{ValidationFacts, ValidationKind};

pub(super) struct NativeFacts {
    pub source: SourceFacts,
    pub graph: GraphFacts,
    pub repository: RepositoryFacts,
    pub validations: ValidationFacts,
}

impl NativeFacts {
    pub fn collect(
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

pub(super) use results::result;
