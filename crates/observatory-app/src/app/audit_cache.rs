use std::sync::Arc;

use observatory_analysis::{AuditExecutionPlan, analyze_scope, plan_analysis};
use observatory_domain::{AuditReport, AuditScope, ProjectSnapshot};

use super::{ObservatoryApp, observe::InspectCache};

impl ObservatoryApp {
    pub(crate) fn cached_audit(
        &mut self,
        snapshot: &ProjectSnapshot,
        scope: AuditScope,
    ) -> (Arc<AuditReport>, Arc<AuditExecutionPlan>) {
        let snapshot_key = format!(
            "{}:{}",
            snapshot.root.display(),
            snapshot.captured_at.to_rfc3339(),
        );
        if let Some(cache) = self.observe.inspect_cache.as_ref().filter(|cache| {
            cache.snapshot_key == snapshot_key
                && cache.scope == scope
                && cache.preferences == self.observe.settings.audit
        }) {
            return (Arc::clone(&cache.report), Arc::clone(&cache.plan));
        }

        let report = Arc::new(analyze_scope(
            snapshot,
            scope.clone(),
            &self.observe.settings.audit,
        ));
        let plan = Arc::new(plan_analysis(scope.kind(), &self.observe.settings.audit));
        self.observe.inspect_cache = Some(InspectCache {
            snapshot_key,
            scope,
            preferences: self.observe.settings.audit.clone(),
            report: Arc::clone(&report),
            plan: Arc::clone(&plan),
        });
        (report, plan)
    }
}
