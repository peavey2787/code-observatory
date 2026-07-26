use std::{
    collections::{BTreeSet, HashMap},
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use globset::{Glob, GlobSet, GlobSetBuilder};
use observatory_config::{ObservatoryConfig, StructureLockConfig};
use observatory_domain::{Alert, AlertCode, Evidence, ProjectSnapshot};
use observatory_project_state::ensure_project_state;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StructureBaseline {
    name: String,
    captured_at: DateTime<Utc>,
    paths: BTreeSet<PathBuf>,
    dependency_edges: BTreeSet<String>,
}

pub fn capture_structure_baselines(snapshot: &ProjectSnapshot, config: &ObservatoryConfig) -> Result<Vec<PathBuf>> {
    let directory = ensure_project_state(&snapshot.root)?.structure_locks;
    fs::create_dir_all(&directory)?;
    let mut written = Vec::new();
    for rule in config.all_structure_locks() {
        let baseline = build_baseline(snapshot, rule)?;
        let path = directory.join(format!("{}.json", safe_name(&rule.name)));
        write_baseline(&path, &baseline)?;
        written.push(path);
    }
    Ok(written)
}

pub fn evaluate_structure_baselines(snapshot: &ProjectSnapshot, config: &ObservatoryConfig) -> Result<Vec<Alert>> {
    let mut alerts = Vec::new();
    for rule in config.all_structure_locks() {
        let path = ensure_project_state(&snapshot.root)?
            .structure_locks
            .join(format!("{}.json", safe_name(&rule.name)));
        if !path.exists() {
            continue;
        }
        let baseline: StructureBaseline = serde_json::from_slice(&fs::read(&path)?)
            .with_context(|| format!("parse structure baseline {}", path.display()))?;
        let current = build_baseline(snapshot, rule)?;
        if rule.deny_new_paths {
            for added in current.paths.difference(&baseline.paths) {
                alerts.push(drift_alert(rule, AlertCode::AddedLockedPath, added, "new path", "path was absent from baseline"));
            }
        }
        if rule.deny_removed_paths {
            for removed in baseline.paths.difference(&current.paths) {
                alerts.push(drift_alert(rule, AlertCode::RemovedLockedPath, removed, "removed path", "path existed in baseline"));
            }
        }
        if rule.lock_dependency_edges {
            for edge in current.dependency_edges.symmetric_difference(&baseline.dependency_edges) {
                alerts.push(Alert {
                    severity: rule.severity,
                    code: AlertCode::DependencyDrift,
                    title: format!("{} dependency drift", rule.name),
                    message: format!("Locked dependency edge changed: {edge}"),
                    evidence: Evidence {
                        file_id: None,
                        symbol_id: None,
                        path: None,
                        range: None,
                        observed: Some(edge.clone()),
                        expected: Some("edge set must match captured baseline".to_owned()),
                    },
                });
            }
        }
    }
    Ok(alerts)
}


fn write_baseline(path: &Path, baseline: &StructureBaseline) -> Result<()> {
    let parent = path.parent().context("structure baseline path has no parent")?;
    fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".structure-baseline-{}.tmp", uuid::Uuid::new_v4()));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(baseline)?)?;
    file.flush()?;
    file.sync_all()?;
    replace_file(&temporary, path)?;
    sync_directory(parent)
}

#[cfg(unix)]
fn replace_file(temporary: &Path, target: &Path) -> Result<()> {
    fs::rename(temporary, target)
        .with_context(|| format!("replace structure baseline {}", target.display()))
}

#[cfg(not(unix))]
fn replace_file(temporary: &Path, target: &Path) -> Result<()> {
    let rollback = target.with_extension("observatory-baseline-rollback");
    if target.exists() {
        fs::rename(target, &rollback)?;
    }
    match fs::rename(temporary, target) {
        Ok(()) => {
            let _ = fs::remove_file(rollback);
            Ok(())
        }
        Err(error) => {
            if rollback.exists() {
                let _ = fs::rename(rollback, target);
            }
            Err(error).context("replace structure baseline with rollback protection")
        }
    }
}

#[cfg(unix)]
fn sync_directory(path: &Path) -> Result<()> {
    File::open(path)?.sync_all().context("sync structure-baseline directory")
}

#[cfg(not(unix))]
fn sync_directory(_path: &Path) -> Result<()> {
    Ok(())
}

fn build_baseline(snapshot: &ProjectSnapshot, rule: &StructureLockConfig) -> Result<StructureBaseline> {
    let include = compile_optional(&rule.include)?;
    let exclude = compile_optional(&rule.exclude)?;
    let roots = rule.roots.iter().map(PathBuf::from).collect::<Vec<_>>();
    let paths = snapshot
        .files
        .iter()
        .map(|file| file.relative_path.clone())
        .filter(|path| roots.iter().any(|root| path.starts_with(root)))
        .filter(|path| include.as_ref().is_none_or(|matcher| matcher.is_match(path)))
        .filter(|path| exclude.as_ref().is_none_or(|matcher| !matcher.is_match(path)))
        .collect::<BTreeSet<_>>();
    let file_paths = snapshot.files.iter().map(|file| (file.id.clone(), file.relative_path.clone())).collect::<HashMap<_, _>>();
    let dependency_edges = snapshot
        .references
        .iter()
        .filter_map(|edge| {
            let source = file_paths.get(&edge.source_file)?;
            let target = file_paths.get(edge.target_file.as_ref()?)?;
            (paths.contains(source) || paths.contains(target)).then(|| format!("{} -> {}", source.display(), target.display()))
        })
        .collect::<BTreeSet<_>>();
    Ok(StructureBaseline {
        name: rule.name.clone(),
        captured_at: Utc::now(),
        paths,
        dependency_edges,
    })
}

fn compile_optional(patterns: &[String]) -> Result<Option<GlobSet>> {
    if patterns.is_empty() {
        return Ok(None);
    }
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(Glob::new(pattern)?);
    }
    Ok(Some(builder.build()?))
}

fn drift_alert(
    rule: &StructureLockConfig,
    code: AlertCode,
    path: &Path,
    observed: &str,
    expected: &str,
) -> Alert {
    Alert {
        severity: rule.severity,
        code,
        title: format!("{} structure drift", rule.name),
        message: format!("{}: {}", path.display(), observed),
        evidence: Evidence {
            file_id: None,
            symbol_id: None,
            path: Some(path.to_path_buf()),
            range: None,
            observed: Some(observed.to_owned()),
            expected: Some(expected.to_owned()),
        },
    }
}

fn safe_name(name: &str) -> String {
    name.chars()
        .map(|character| if character.is_ascii_alphanumeric() || character == '-' || character == '_' { character } else { '-' })
        .collect()
}
