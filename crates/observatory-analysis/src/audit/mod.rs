mod evaluate;
mod health;
mod hotspots;
mod native;
mod plan;
mod provider;
mod scope;

use observatory_domain::{
    AuditReport, AuditRunMetadata, AuditScope, MetricMaturity, MetricState, MetricValue,
    PresentationLevel, ProjectSnapshot, metric_definitions,
};
use observatory_project_state::AuditPreferences;

pub use plan::{AuditExecutionPlan, AuditStage, plan_analysis};
pub use provider::{MetricProvider, ProviderCapability, ProviderContext, ProviderIdentity};

#[must_use]
pub fn analyze_scope(
    snapshot: &ProjectSnapshot,
    scope: AuditScope,
    preferences: &AuditPreferences,
) -> AuditReport {
    let definitions = metric_definitions();
    let data = scope::collect(snapshot, &scope);
    let hotspots = hotspots::calculate(&data);
    let mut results = evaluate::evaluate_all(
        snapshot,
        &scope,
        &data,
        &definitions,
        preferences,
    );
    let health = health::calculate(&definitions, &results, preferences);
    update_synthesis(&mut results, &health, &hotspots);
    AuditReport {
        run: AuditRunMetadata {
            analyzed_at: chrono::Utc::now(),
            snapshot_captured_at: snapshot.captured_at.clone(),
            profile: preferences.profile.label().to_owned(),
            git_head: snapshot.git.head.clone(),
            source_root: snapshot.root.clone(),
        },
        scope,
        health,
        results,
        hotspots,
        source_file_count: data.files.len(),
        physical_file_count: data.physical_file_count,
        presentation_levels: PresentationLevel::ALL.to_vec(),
        maturity_floor: MetricMaturity::Planned,
    }
}

fn update_synthesis(
    results: &mut [observatory_domain::MetricResult],
    health: &observatory_domain::HealthSummary,
    hotspots: &[observatory_domain::HotspotSummary],
) {
    if let Some(result) = results
        .iter_mut()
        .find(|result| result.metric_id == "executive.health_index")
    {
        result.state = MetricState::Informational;
        result.value = health.score.map(MetricValue::Percent);
        result.normalized_score = health.score;
        result.coverage_percent = health.coverage_percent;
        result.confidence = health.confidence;
        result.evidence_kind = observatory_domain::EvidenceKind::StaticAnalysis;
        result.provider = "Coverage-aware health synthesis".to_owned();
        result.explanation = format!(
            "Composite health with {:.1}% analysis coverage.",
            health.coverage_percent
        );
    }
    if let Some(result) = results
        .iter_mut()
        .find(|result| result.metric_id == "risk.hotspot_multiplier")
    {
        let maximum = hotspots
            .iter()
            .map(|hotspot| hotspot.risk_score)
            .reduce(f64::max);
        result.state = MetricState::Informational;
        result.value = maximum.map(MetricValue::Number);
        result.normalized_score = None;
        result.coverage_percent = 100.0;
        result.confidence = observatory_domain::Confidence::Medium;
        result.evidence_kind = observatory_domain::EvidenceKind::StaticAnalysis;
        result.provider = "Hotspot prioritization engine".to_owned();
        result.explanation =
            "Maximum local hotspot proxy across files in the selected scope.".to_owned();
        result.limitations = vec![concat!(
            "The current multiplier uses complexity, source size, and duplication. ",
            "Security density, dependency fan-out, and 90-day churn remain unavailable ",
            "until their dedicated providers run."
        )
        .to_owned()];
    }
    if let Some(result) = results
        .iter_mut()
        .find(|result| result.metric_id == "risk.top_five_hotspots")
    {
        result.state = MetricState::Informational;
        result.value = Some(MetricValue::Count(hotspots.len() as u64));
        result.coverage_percent = 100.0;
        result.confidence = observatory_domain::Confidence::Medium;
        result.evidence_kind = observatory_domain::EvidenceKind::StaticAnalysis;
        result.provider = "Hotspot prioritization engine".to_owned();
        result.explanation = "Highest-risk files available for the selected scope.".to_owned();
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::Utc;
    use observatory_domain::{
        AffectedSurface, AgentAccessMode, AuditScope, CoverageSummary, EvidenceKind,
        GitSummary, MetricState, ProjectSnapshot, RepositoryMetrics, ValidationRun,
        ValidationStatus,
    };
    use observatory_project_state::AuditPreferences;

    use super::analyze_scope;

    #[test]
    fn empty_repository_keeps_missing_metrics_visible() {
        let snapshot = empty_snapshot();
        let report = analyze_scope(
            &snapshot,
            AuditScope::Repository,
            &AuditPreferences::default(),
        );
        assert!(report.results.len() >= 100);
        assert!(report.result("size.physical_loc").is_some());
        assert!(report.result("assurance.undefined_behavior_freedom").is_some());
    }

    #[test]
    fn generic_formal_log_is_inventory_not_a_discharged_proof() {
        let mut snapshot = empty_snapshot();
        snapshot.validation_runs.push(ValidationRun {
            name: "Verus formal verification".to_owned(),
            status: ValidationStatus::Passed,
            exit_code: Some(0),
            duration_ms: 10,
            output: "verification completed".to_owned(),
            finished_at: Utc::now(),
        });
        let mut preferences = AuditPreferences::default();
        preferences.set_metric_enabled("assurance.proof_discharge", true);

        let report = analyze_scope(&snapshot, AuditScope::Repository, &preferences);
        let result = report
            .result("assurance.proof_discharge")
            .expect("formal metric must be registered");

        assert_eq!(result.state, MetricState::Informational);
        assert_eq!(result.evidence_kind, EvidenceKind::ExternalTool);
        assert_eq!(result.normalized_score, None);
        assert!(
            result
                .limitations
                .iter()
                .any(|limitation| limitation.contains("does not discharge"))
        );
    }

    fn empty_snapshot() -> ProjectSnapshot {
        ProjectSnapshot {
            root: PathBuf::from("/tmp/project"),
            captured_at: Utc::now(),
            scan_duration_ms: 0,
            project_entries: Vec::new(),
            files: Vec::new(),
            symbols: Vec::new(),
            references: Vec::new(),
            temporal_coupling: Vec::new(),
            metrics: RepositoryMetrics::default(),
            trends: Vec::new(),
            coverage: CoverageSummary::default(),
            git: GitSummary::default(),
            affected: AffectedSurface::default(),
            validation_runs: Vec::new(),
            alerts: Vec::new(),
            agent_access: AgentAccessMode::ObserveOnly,
        }
    }
}
