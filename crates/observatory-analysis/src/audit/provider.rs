use observatory_domain::{
    AuditScope, AuditScopeKind, EvidenceKind, MetricDefinition, MetricResult, ProjectSnapshot,
};
use observatory_project_state::AuditPreferences;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderIdentity {
    pub name: String,
    pub tool: Option<String>,
    pub tool_identity: Option<String>,
    pub requires_network: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderCapability {
    pub evidence_kind: EvidenceKind,
    pub scope: AuditScopeKind,
}

pub struct ProviderContext<'a> {
    pub snapshot: &'a ProjectSnapshot,
    pub scope: &'a AuditScope,
    pub preferences: &'a AuditPreferences,
}

pub trait MetricProvider: Send + Sync {
    fn identity(&self) -> ProviderIdentity;
    fn capabilities(&self) -> &[ProviderCapability];
    fn evaluate(
        &self,
        context: &ProviderContext<'_>,
        definition: &MetricDefinition,
    ) -> Option<MetricResult>;
}
