mod audit;
mod coverage;
mod crawler;
mod duplication;
mod guardrails;
mod impact;
mod metrics;
mod resolver;

pub use audit::{
    AuditExecutionPlan, AuditStage, MetricProvider, ProviderCapability, ProviderContext,
    ProviderIdentity, analyze_scope, plan_analysis,
};
pub use crawler::scan_project;
pub use impact::calculate_impact;
