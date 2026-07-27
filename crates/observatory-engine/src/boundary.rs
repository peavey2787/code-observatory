use std::collections::HashSet;

use anyhow::{Result, bail};
use observatory_domain::{
    AffectedSurface, ImpactItem, ProjectSnapshot, is_inspectable_project_path,
};

/// Applies the project-boundary invariant before a snapshot reaches analysis or the GUI.
/// Upstream layers enforce the same rule, but this pass fails closed if a future
/// crawler, Git, or impact regression mixes Observatory-owned or foreign paths into
/// the open project.
pub(crate) fn enforce(snapshot: &mut ProjectSnapshot) -> Result<()> {
    let mut rejected = 0_usize;

    snapshot.project_entries.retain(|entry| {
        let keep = is_inspectable_project_path(&entry.relative_path);
        rejected += if keep { 0 } else { 1 };
        keep
    });

    snapshot.files.retain(|file| {
        let keep = is_inspectable_project_path(&file.relative_path);
        rejected += if keep { 0 } else { 1 };
        keep
    });
    let file_ids = snapshot
        .files
        .iter()
        .map(|file| file.id.as_str())
        .collect::<HashSet<_>>();

    snapshot.symbols.retain(|symbol| {
        let keep = file_ids.contains(symbol.file_id.as_str());
        rejected += if keep { 0 } else { 1 };
        keep
    });
    let symbol_ids = snapshot
        .symbols
        .iter()
        .map(|symbol| symbol.id.as_str())
        .collect::<HashSet<_>>();

    snapshot.references.retain(|edge| {
        let source_exists = file_ids.contains(edge.source_file.as_str());
        let target_file_exists = edge
            .target_file
            .as_deref()
            .is_none_or(|target| file_ids.contains(target));
        let source_symbol_exists = edge
            .source_symbol
            .as_deref()
            .is_none_or(|source| symbol_ids.contains(source));
        let target_symbol_exists = edge
            .target_symbol
            .as_deref()
            .is_none_or(|target| symbol_ids.contains(target));
        let keep = source_exists
            && target_file_exists
            && source_symbol_exists
            && target_symbol_exists;
        rejected += if keep { 0 } else { 1 };
        keep
    });

    snapshot.git.changes.retain(|change| {
        let keep = is_inspectable_project_path(&change.path)
            && change
                .old_path
                .as_deref()
                .is_none_or(is_inspectable_project_path);
        rejected += if keep { 0 } else { 1 };
        keep
    });
    snapshot.git.prior_symbols_touched.retain(|touch| {
        let keep = is_inspectable_project_path(&touch.path);
        rejected += if keep { 0 } else { 1 };
        keep
    });
    snapshot.git.dirty = !snapshot.git.changes.is_empty();

    snapshot.temporal_coupling.retain(|coupling| {
        let keep = is_inspectable_project_path(&coupling.left)
            && is_inspectable_project_path(&coupling.right);
        rejected += if keep { 0 } else { 1 };
        keep
    });

    rejected += retain_affected(&mut snapshot.affected);
    snapshot.alerts.retain(|alert| {
        let keep = alert
            .evidence
            .path
            .as_deref()
            .is_none_or(is_inspectable_project_path);
        rejected += if keep { 0 } else { 1 };
        keep
    });

    if rejected > 0 {
        bail!(
            "project boundary rejected {rejected} mixed records; the snapshot was not published"
        );
    }
    Ok(())
}

fn retain_affected(affected: &mut AffectedSurface) -> usize {
    let before_files = affected.changed_files.len();
    affected
        .changed_files
        .retain(|path| is_inspectable_project_path(path));
    let mut rejected = before_files.saturating_sub(affected.changed_files.len());
    rejected += retain_impact_items(&mut affected.public_apis);
    rejected += retain_impact_items(&mut affected.behaviors);
    rejected += retain_impact_items(&mut affected.callers);
    rejected += retain_impact_items(&mut affected.tests);
    rejected
}

fn retain_impact_items(items: &mut Vec<ImpactItem>) -> usize {
    let before = items.len();
    items.retain(|item| is_inspectable_project_path(&item.path));
    before.saturating_sub(items.len())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use observatory_domain::{
        AgentAccessMode, CoverageSummary, FileRecord, GitChange, GitChangeKind, GitSummary,
        LanguageKind, ProjectSnapshot, RepositoryMetrics,
    };

    use super::*;

    #[test]
    fn mixed_project_data_fails_closed() {
        let owned = PathBuf::from(".observatory/cache/metrics.jsonl");
        let mut snapshot = ProjectSnapshot {
            root: PathBuf::from("/tmp/project"),
            captured_at: chrono::Utc::now(),
            scan_duration_ms: 1,
            project_entries: vec![observatory_domain::ProjectEntry {
                relative_path: owned.clone(),
                kind: observatory_domain::ProjectEntryKind::File,
                size_bytes: 10,
            }],
            files: vec![FileRecord {
                id: "owned".to_owned(),
                relative_path: owned.clone(),
                language: LanguageKind::Json,
                size_bytes: 10,
                total_lines: 1,
                code_lines: 1,
                blank_lines: 0,
                comment_lines: 0,
                function_count: 0,
                complexity: 0,
                maximum_function_complexity: 0,
                readability_score: 100.0,
                duplication_percent: 0.0,
                coverage_percent: None,
                parse_error_count: 0,
                content_hash: String::new(),
                modified_at: None,
            }],
            symbols: Vec::new(),
            references: Vec::new(),
            temporal_coupling: Vec::new(),
            metrics: RepositoryMetrics::default(),
            trends: Vec::new(),
            coverage: CoverageSummary::default(),
            git: GitSummary {
                available: true,
                dirty: true,
                changes: vec![GitChange {
                    path: owned.clone(),
                    old_path: None,
                    kind: GitChangeKind::Untracked,
                    staged: false,
                    additions: 1,
                    deletions: 0,
                    changed_ranges: Vec::new(),
                    removed_ranges: Vec::new(),
                }],
                ..GitSummary::default()
            },
            affected: AffectedSurface {
                changed_files: vec![owned],
                ..AffectedSurface::default()
            },
            validation_runs: Vec::new(),
            alerts: Vec::new(),
            agent_access: AgentAccessMode::ObserveOnly,
        };

        let error = enforce(&mut snapshot).expect_err("mixed data must fail closed");
        assert!(snapshot.project_entries.is_empty());
        assert!(snapshot.files.is_empty());
        assert!(snapshot.git.changes.is_empty());
        assert!(snapshot.affected.changed_files.is_empty());
        assert!(error.to_string().contains("snapshot was not published"));
    }
}
