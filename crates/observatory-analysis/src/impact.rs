use std::{collections::HashSet, path::PathBuf};

use observatory_config::ObservatoryConfig;
use observatory_domain::{
    AffectedSurface, Confidence, GitChangeKind, ImpactItem, ProjectSnapshot, SymbolKind,
    SymbolRecord, Visibility,
};

pub fn calculate_impact(snapshot: &ProjectSnapshot, config: &ObservatoryConfig) -> AffectedSurface {
    let changed_files = snapshot.git.changes.iter().map(|change| change.path.clone()).collect::<Vec<_>>();
    let changed_symbols = snapshot
        .symbols
        .iter()
        .filter(|symbol| symbol_changed(snapshot, symbol))
        .collect::<Vec<_>>();
    let changed_symbol_ids = changed_symbols.iter().map(|symbol| symbol.id.clone()).collect::<HashSet<_>>();
    let prior_names = snapshot
        .git
        .prior_symbols_touched
        .iter()
        .map(|symbol| symbol.name.clone())
        .collect::<HashSet<_>>();

    let mut public_apis = changed_symbols
        .iter()
        .filter(|symbol| symbol.visibility == Visibility::Public)
        .filter_map(|symbol| {
            snapshot.file(&symbol.file_id).map(|file| ImpactItem {
                path: file.relative_path.clone(),
                symbol: Some(symbol.name.clone()),
                reason: "A changed diff hunk intersects this public definition".to_owned(),
                confidence: Confidence::Exact,
            })
        })
        .collect::<Vec<_>>();
    public_apis.extend(
        snapshot
            .git
            .prior_symbols_touched
            .iter()
            .filter(|symbol| symbol.visibility == Visibility::Public)
            .map(|symbol| ImpactItem {
                path: symbol.path.clone(),
                symbol: Some(symbol.name.clone()),
                reason: "Removed lines intersected this prior public definition".to_owned(),
                confidence: Confidence::Exact,
            }),
    );
    deduplicate(&mut public_apis);

    let mut behaviors = changed_symbols
        .iter()
        .filter(|symbol| matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method))
        .filter_map(|symbol| {
            snapshot.file(&symbol.file_id).map(|file| ImpactItem {
                path: file.relative_path.clone(),
                symbol: Some(symbol.name.clone()),
                reason: "A changed diff hunk intersects this executable definition".to_owned(),
                confidence: Confidence::Exact,
            })
        })
        .collect::<Vec<_>>();
    behaviors.extend(
        snapshot
            .git
            .prior_symbols_touched
            .iter()
            .filter(|symbol| matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method))
            .map(|symbol| ImpactItem {
                path: symbol.path.clone(),
                symbol: Some(symbol.name.clone()),
                reason: "Removed lines intersected this prior executable definition".to_owned(),
                confidence: Confidence::Exact,
            }),
    );
    deduplicate(&mut behaviors);

    let mut callers = snapshot
        .references
        .iter()
        .filter(|edge| {
            let confidence_allowed = config.advanced.impact.include_probable_references
                || matches!(edge.confidence, Confidence::Exact | Confidence::High);
            confidence_allowed
                && (edge.target_symbol.as_ref().is_some_and(|id| changed_symbol_ids.contains(id))
                    || (edge.target_symbol.is_none() && prior_names.contains(&edge.referenced_name)))
        })
        .filter_map(|edge| {
            snapshot.file(&edge.source_file).map(|file| ImpactItem {
                path: file.relative_path.clone(),
                symbol: edge.source_symbol.as_ref().and_then(|id| {
                    snapshot.symbols.iter().find(|symbol| &symbol.id == id).map(|symbol| symbol.name.clone())
                }),
                reason: format!("References changed symbol `{}`", edge.referenced_name),
                confidence: if edge.target_symbol.is_some() {
                    edge.confidence
                } else {
                    Confidence::Medium
                },
            })
        })
        .collect::<Vec<_>>();

    if config.advanced.impact.include_temporal_coupling {
        for coupling in &snapshot.temporal_coupling {
            let changed_left = changed_files.contains(&coupling.left);
            let changed_right = changed_files.contains(&coupling.right);
            let coupled = if changed_left {
                Some(&coupling.right)
            } else if changed_right {
                Some(&coupling.left)
            } else {
                None
            };
            if let Some(path) = coupled {
                callers.push(ImpactItem {
                    path: path.clone(),
                    symbol: None,
                    reason: format!("Changes with the edited file in {:.0}% of shared history", coupling.coupling * 100.0),
                    confidence: Confidence::Medium,
                });
            }
        }
    }

    deduplicate(&mut callers);
    let mut tests = callers
        .iter()
        .filter(|item| is_test_path(&item.path))
        .cloned()
        .collect::<Vec<_>>();
    tests.extend(
        changed_symbols
            .iter()
            .filter(|symbol| symbol.is_test)
            .filter_map(|symbol| snapshot.file(&symbol.file_id).map(|file| ImpactItem {
                path: file.relative_path.clone(),
                symbol: Some(symbol.name.clone()),
                reason: "A changed diff hunk intersects this test definition".to_owned(),
                confidence: Confidence::Exact,
            })),
    );
    tests.extend(
        snapshot
            .git
            .prior_symbols_touched
            .iter()
            .filter(|symbol| symbol.is_test)
            .map(|symbol| ImpactItem {
                path: symbol.path.clone(),
                symbol: Some(symbol.name.clone()),
                reason: "Removed lines intersected this prior test definition".to_owned(),
                confidence: Confidence::Exact,
            }),
    );
    deduplicate(&mut tests);

    let limit = config.advanced.impact.maximum_results_per_group;
    AffectedSurface {
        changed_files,
        public_apis: public_apis.into_iter().take(limit).collect(),
        behaviors: behaviors.into_iter().take(limit).collect(),
        callers: callers.into_iter().take(limit).collect(),
        tests: tests.into_iter().take(limit).collect(),
    }
}

fn symbol_changed(snapshot: &ProjectSnapshot, symbol: &SymbolRecord) -> bool {
    let Some(file) = snapshot.file(&symbol.file_id) else {
        return false;
    };
    let Some(change) = snapshot.git.changes.iter().find(|change| change.path == file.relative_path) else {
        return false;
    };
    if matches!(change.kind, GitChangeKind::Added | GitChangeKind::Untracked) || change.changed_ranges.is_empty() {
        return true;
    }
    change.changed_ranges.iter().any(|range| {
        let start = range.start_line;
        let end = start.saturating_add(range.line_count.max(1).saturating_sub(1));
        start <= symbol.range.end_line && end >= symbol.range.start_line
    })
}

fn deduplicate(items: &mut Vec<ImpactItem>) {
    let mut seen = HashSet::new();
    items.retain(|item| seen.insert((item.path.clone(), item.symbol.clone(), item.reason.clone())));
}

fn is_test_path(path: &PathBuf) -> bool {
    let value = path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    value.contains("/tests/")
        || value.starts_with("tests/")
        || value.contains("/test/")
        || value.ends_with("_test.rs")
        || value.ends_with("_test.py")
        || value.ends_with(".test.ts")
        || value.ends_with(".spec.ts")
        || value.ends_with(".test.tsx")
        || value.ends_with(".spec.tsx")
}
