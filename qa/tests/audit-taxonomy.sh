#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

CATALOG='crates/observatory-domain/src/audit/catalog'
DOMAIN='crates/observatory-domain/src/audit'
ANALYSIS='crates/observatory-analysis/src/audit'
SETTINGS='crates/observatory-project-state/src/audit_settings.rs'
INSPECT='crates/observatory-app/src/app/observe/inspect'
CANVAS_NODES='crates/observatory-app/src/app/observe/support/canvas_nodes.rs'
CACHE='crates/observatory-app/src/app/audit_cache.rs'

python3 - <<'PY'
from pathlib import Path
import re

root = Path('crates/observatory-domain/src/audit/catalog')
text = '\n'.join(path.read_text() for path in root.glob('*.rs'))
metric_ids = re.findall(r'(?:m|metric)\("([^"]+)"', text)
assert len(metric_ids) >= 100, len(metric_ids)
assert len(metric_ids) == len(set(metric_ids)), 'duplicate metric IDs'
required = {
    'executive.health_index',
    'size.physical_loc',
    'complexity.cognitive',
    'security.interprocedural_taint',
    'privacy.non_interference',
    'supply_chain.sbom_slsa',
    'crypto.secret_dependent_branching',
    'assurance.proof_discharge',
    'assurance.undefined_behavior_freedom',
}
missing = sorted(required.difference(metric_ids))
assert not missing, missing
PY

for file in \
  "$DOMAIN/types.rs" \
  "$DOMAIN/scope.rs" \
  "$DOMAIN/result.rs" \
  "$ANALYSIS/provider.rs" \
  "$ANALYSIS/plan.rs" \
  "$ANALYSIS/health.rs" \
  "$SETTINGS" \
  "$INSPECT/mod.rs" \
  "$INSPECT/metrics.rs" \
  "$INSPECT/settings.rs"; do
  [[ -f "$file" ]]
done

grep -Fq 'Snippet' "$DOMAIN/scope.rs"
grep -Fq 'SelectedNodes' "$DOMAIN/scope.rs"
grep -Fq 'Repository' "$DOMAIN/scope.rs"
grep -Fq 'EvidenceKind::FormalProof' "$ANALYSIS/plan.rs"
grep -Fq 'No source-bound formal proof receipt' "$ANALYSIS/evaluate.rs"
grep -Fq 'MetricState::NotRun' "$ANALYSIS/evaluate.rs"
grep -Fq 'include_heuristics_in_health' "$ANALYSIS/health.rs"
grep -Fq 'block_on_missing_required_metrics' "$ANALYSIS/health.rs"
grep -Fq 'interactive_source_file_limit' "$SETTINGS"
grep -Fq 'interactive_source_megabyte_limit' "$SETTINGS"
grep -Fq 'coverage_percent' "$DOMAIN/result.rs"
grep -Fq 'coverage_fraction' "$ANALYSIS/health.rs"
grep -Fq 'AuditProfile::ALL' "$INSPECT/settings.rs"
grep -Fq 'set_metric_enabled' "$INSPECT/settings.rs"
grep -Fq 'Health weight' "$INSPECT/settings.rs"
grep -Fq 'Warn below' "$INSPECT/settings.rs"
grep -Fq 'Fail below' "$INSPECT/settings.rs"
grep -Fq 'Button::new("Inspect")' "$CANVAS_NODES"
grep -Fq 'observe-inspect-scroll' "$INSPECT/mod.rs"
grep -Fq 'PresentationLevel::Assurance' "$INSPECT/mod.rs"
grep -Fq 'PresentationLevel::Summary' "$INSPECT/mod.rs"
grep -Fq 'Executive synthesis details' "$INSPECT/mod.rs"
grep -Fq 'Observed evidence' "$INSPECT/metrics.rs"
grep -Fq 'Required evidence' "$INSPECT/metrics.rs"
grep -Fq 'cached_audit' "$CACHE"

grep -Fq 'show_viewport_immediate' "$INSPECT/mod.rs"
grep -Fq 'Run all tests (including disabled)' "$INSPECT/mod.rs"
grep -Fq 'Refresh enabled tests' "$INSPECT/mod.rs"
grep -Fq 'RunMetric' "$INSPECT/mod.rs"
grep -Fq 'checkbox(&mut enabled' "$INSPECT/metrics.rs"

printf 'Audit taxonomy, generic scopes, configuration, evidence states, and layered Inspect checks passed.\n'
