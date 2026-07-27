#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

GRAPH_TOOLBAR='crates/observatory-app/src/app/observe/graph_toolbar.rs'
[[ ! -e crates/observatory-app/src/app/explorer.rs ]]
! grep -RqsE 'View::Explorer|mod explorer|Code Map|code map' \
  crates/observatory-app/src README.md docs/spec

grep -Fq 'Self::Observe' crates/observatory-app/src/app.rs
for module in topology symbols dependencies canvas actions model breadcrumbs palette reference_actions management file_manager physical_file_actions clipboard custom_categories settings_panel graph_toolbar; do
  [[ -f "crates/observatory-app/src/app/observe/$module.rs" ]]
done


# Physical topology must be independent from source indexing. Otherwise ignored,
# binary, oversized, or non-UTF-8 descendants disappear and navigation truncates.
grep -Fq 'project_entries: Vec<ProjectEntry>' crates/observatory-domain/src/model.rs
grep -Fq 'discover_project_entries' crates/observatory-analysis/src/crawler.rs
grep -Fq '.git_ignore(false)' crates/observatory-analysis/src/crawler.rs
grep -Fq '.ignore(false)' crates/observatory-analysis/src/crawler.rs
grep -Fq 'for entry in &snapshot.project_entries' crates/observatory-app/src/app/observe/topology.rs
grep -Fq 'physical_tree_reaches_beyond_source_indexing_and_four_layers' crates/observatory-app/src/app/observe/topology.rs
! grep -Fq 'for file in &snapshot.files' crates/observatory-app/src/app/observe/topology.rs

grep -Fq 'ObserveViewKind::Topology' crates/observatory-app/src/app/observe/mod.rs
grep -Fq 'ObserveViewKind::Symbols' crates/observatory-app/src/app/observe/mod.rs
grep -Fq 'ObserveViewKind::Dependencies' crates/observatory-app/src/app/observe/mod.rs
grep -Fq 'breadcrumbs::show' crates/observatory-app/src/app/observe/mod.rs
grep -Fq 'Customize colors' "$GRAPH_TOOLBAR"
grep -Fq 'ObserveColors' crates/observatory-project-state/src/settings.rs
grep -Fq 'id: Some(edge.id.clone())' crates/observatory-app/src/app/observe/symbols.rs
grep -Fq 'id: Some(edge.id.clone())' crates/observatory-app/src/app/observe/dependencies.rs

grep -Fq 'reference_corrections' crates/observatory-project-state/src/settings.rs
grep -Fq 'snapshot was not published' crates/observatory-engine/src/boundary.rs
grep -Fq 'belongs_to_open_project' crates/observatory-app/src/app/project.rs
grep -Fq '.code-observatory-write-' crates/observatory-guard/src/safe_write.rs
grep -Fq 'starts_with(".code-observatory-")' crates/observatory-domain/src/project_path.rs
! grep -Fq 'import.line, ReferenceKind' crates/observatory-analysis/src/resolver.rs
! grep -Fq 'call.line, ReferenceKind' crates/observatory-analysis/src/resolver.rs
python3 - <<'PY'
from pathlib import Path
engine = Path('crates/observatory-engine/src/lib.rs').read_text(encoding='utf-8')
build = engine[engine.index('fn build_snapshot'): ]
pre_boundary = build.index('boundary::enforce')
corrections = build.index('corrections::apply')
impact = build.index('snapshot.affected = calculate_impact')
final_boundary = build.rindex('boundary::enforce')
if not pre_boundary < corrections < impact < final_boundary:
    raise SystemExit(
        'input isolation must precede corrections; corrections must precede impact; '
        'final isolation must follow impact'
    )

required = {
    'crates/observatory-analysis/src/crawler.rs': 'is_inspectable_project_path',
    'crates/observatory-git/src/status.rs': 'is_inspectable_project_path',
    'crates/observatory-git/src/history.rs': 'is_inspectable_project_path',
    'crates/observatory-engine/src/boundary.rs': 'is_inspectable_project_path',
}
for filename, marker in required.items():
    if marker not in Path(filename).read_text(encoding='utf-8'):
        raise SystemExit(f'{filename} bypasses the shared project boundary')
PY

printf 'Observe workspace architecture passed.\n'
