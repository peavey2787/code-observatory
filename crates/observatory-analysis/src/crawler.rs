use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use globset::{Glob, GlobSet, GlobSetBuilder};
use ignore::WalkBuilder;
use observatory_config::ObservatoryConfig;
use observatory_domain::{
    AgentAccessMode, AffectedSurface, FileRecord, GitSummary, ProjectEntry, ProjectEntryKind,
    ProjectSnapshot, SymbolRecord, is_inspectable_project_path,
};
use observatory_languages::{ParsedFile, RawCall, RawImport, detect_language, parse_source};
use rayon::prelude::*;

use crate::{coverage, duplication, guardrails, metrics, resolver};

#[derive(Debug)]
pub(crate) struct IndexedFile {
    pub file: FileRecord,
    pub symbols: Vec<SymbolRecord>,
    pub calls: Vec<RawCall>,
    pub imports: Vec<RawImport>,
    pub normalized_code_lines: Vec<String>,
}

pub fn scan_project(root: &Path, config: &ObservatoryConfig) -> Result<ProjectSnapshot> {
    let started = Instant::now();
    let root = root.canonicalize().with_context(|| format!("open project {}", root.display()))?;
    let project_entries = discover_project_entries(&root);
    let paths = discover_files(&root, config)?;
    let mut indexed = paths
        .par_iter()
        .filter_map(|path| match index_file(&root, path, config) {
            Ok(Some(file)) => Some(file),
            Ok(None) => None,
            Err(error) => {
                eprintln!("Code Observatory skipped {}: {error:#}", path.display());
                None
            }
        })
        .collect::<Vec<_>>();
    indexed.sort_by(|left, right| left.file.relative_path.cmp(&right.file.relative_path));

    duplication::apply_duplication(&mut indexed);
    let coverage = coverage::load_coverage(&root, &mut indexed);
    let (symbols, references) = resolver::resolve(
        &indexed,
        config.advanced.symbol_link_confidence_floor,
    );
    let files = indexed.into_iter().map(|entry| entry.file).collect::<Vec<_>>();
    let repository_metrics = metrics::summarize(&files, &symbols);
    let mut snapshot = ProjectSnapshot {
        root,
        captured_at: Utc::now(),
        scan_duration_ms: started.elapsed().as_millis(),
        project_entries,
        files,
        symbols,
        references,
        temporal_coupling: Vec::new(),
        metrics: repository_metrics,
        trends: Vec::new(),
        coverage,
        git: GitSummary::default(),
        affected: AffectedSurface::default(),
        validation_runs: Vec::new(),
        alerts: Vec::new(),
        agent_access: AgentAccessMode::ObserveOnly,
    };
    snapshot.alerts = guardrails::evaluate(&snapshot, config);
    Ok(snapshot)
}


fn discover_project_entries(root: &Path) -> Vec<ProjectEntry> {
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(false)
        .ignore(false)
        .git_ignore(false)
        .git_global(false)
        .git_exclude(false)
        .follow_links(false)
        .parents(false);

    let mut entries = Vec::new();
    for result in builder.build() {
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                eprintln!("Code Observatory could not inspect a filesystem entry: {error:#}");
                continue;
            }
        };
        let path = entry.path();
        let Ok(relative_path) = path.strip_prefix(root) else {
            continue;
        };
        if relative_path.as_os_str().is_empty() || !is_inspectable_project_path(relative_path) {
            continue;
        }
        let Some(file_type) = entry.file_type() else {
            continue;
        };
        let kind = if file_type.is_dir() {
            ProjectEntryKind::Directory
        } else if file_type.is_file() {
            ProjectEntryKind::File
        } else {
            continue;
        };
        let size_bytes = if kind == ProjectEntryKind::File {
            entry.metadata().map_or(0, |metadata| metadata.len())
        } else {
            0
        };
        entries.push(ProjectEntry {
            relative_path: relative_path.to_path_buf(),
            kind,
            size_bytes,
        });
    }
    entries.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    entries.dedup_by(|left, right| left.relative_path == right.relative_path);
    entries
}

fn discover_files(root: &Path, config: &ObservatoryConfig) -> Result<Vec<PathBuf>> {
    let includes = compile_globs(&config.advanced.include)?;
    let excludes = compile_globs(&config.advanced.exclude)?;
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(false)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .follow_links(false)
        .parents(true);

    let mut paths = Vec::new();
    for entry in builder.build() {
        let entry = entry?;
        let Some(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        let path = entry.into_path();
        let relative = path.strip_prefix(root).unwrap_or(&path);
        if !is_inspectable_project_path(relative)
            || excludes.is_match(relative)
            || !includes.is_match(relative)
        {
            continue;
        }
        paths.push(path);
    }
    Ok(paths)
}

fn compile_globs(patterns: &[String]) -> Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(Glob::new(pattern).with_context(|| format!("invalid glob {pattern}"))?);
    }
    builder.build().context("build path matcher")
}

fn index_file(root: &Path, path: &Path, config: &ObservatoryConfig) -> Result<Option<IndexedFile>> {
    let metadata = fs::metadata(path)?;
    if metadata.len() > config.advanced.max_file_bytes {
        return Ok(None);
    }
    let bytes = fs::read(path)?;
    let Ok(source) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    let relative_path = path.strip_prefix(root).unwrap_or(path).to_path_buf();
    let language = detect_language(path);
    let parsed = if language.is_parsed() {
        parse_source(language, &source).unwrap_or_else(|_| ParsedFile {
            parse_error_count: 1,
            ..ParsedFile::default()
        })
    } else {
        ParsedFile::default()
    };
    let line_stats = metrics::line_stats(&source, language);
    let file_id = stable_id(&relative_path.to_string_lossy());
    let mut symbol_occurrences = HashMap::<(u8, String), usize>::new();
    let symbols = parsed
        .symbols
        .iter()
        .map(|raw| {
            let occurrence = symbol_occurrences
                .entry((raw.kind as u8, raw.name.clone()))
                .or_default();
            let id = stable_id(&format!(
                "{}:{}:{}:{}",
                relative_path.display(),
                raw.name,
                raw.kind as u8,
                *occurrence,
            ));
            *occurrence += 1;
            SymbolRecord {
                id,
                file_id: file_id.clone(),
                name: raw.name.clone(),
                qualified_name: format!("{}::{}", relative_path.display(), raw.name),
                kind: raw.kind,
                visibility: raw.visibility,
                range: raw.range,
                signature: raw.signature.clone(),
                line_count: raw.range.end_line.saturating_sub(raw.range.start_line) + 1,
                complexity: raw.complexity,
                is_test: raw.is_test || is_test_path(&relative_path),
            }
        })
        .collect::<Vec<_>>();
    let maximum_function_complexity = symbols.iter().map(|symbol| symbol.complexity).max().unwrap_or(0);
    let function_count = symbols
        .iter()
        .filter(|symbol| matches!(symbol.kind, observatory_domain::SymbolKind::Function | observatory_domain::SymbolKind::Method))
        .count();
    let readability = metrics::readability_score(
        &source,
        language,
        &symbols,
        parsed.branch_lines.len(),
        config,
    );
    let modified_at = metadata.modified().ok().map(DateTime::<Utc>::from);
    let content_hash = blake3::hash(source.as_bytes()).to_hex().to_string();
    let normalized_code_lines = metrics::normalized_code_lines(&source, language);

    Ok(Some(IndexedFile {
        file: FileRecord {
            id: file_id,
            relative_path,
            language,
            size_bytes: metadata.len(),
            total_lines: line_stats.total,
            code_lines: line_stats.code,
            blank_lines: line_stats.blank,
            comment_lines: line_stats.comment,
            function_count,
            complexity: parsed.branch_lines.len() + usize::from(line_stats.code > 0),
            maximum_function_complexity,
            readability_score: readability,
            duplication_percent: 0.0,
            coverage_percent: None,
            parse_error_count: parsed.parse_error_count,
            content_hash,
            modified_at,
        },
        symbols,
        calls: parsed.calls,
        imports: parsed.imports,
        normalized_code_lines,
    }))
}

fn stable_id(value: &str) -> String {
    blake3::hash(value.as_bytes()).to_hex().to_string()[..20].to_owned()
}

fn is_test_path(path: &Path) -> bool {
    let text = path.to_string_lossy().to_ascii_lowercase();
    text.contains("/tests/")
        || text.starts_with("tests/")
        || text.contains("/test/")
        || text.ends_with("_test.rs")
        || text.ends_with(".test.ts")
        || text.ends_with(".spec.ts")
        || text.ends_with("_test.py")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::discover_project_entries;

    #[test]
    fn physical_topology_ignores_source_index_filters_and_has_no_depth_cap() {
        let directory = tempfile::tempdir().expect("temporary project");
        fs::write(directory.path().join(".gitignore"), "ignored\n").expect("gitignore");
        let mut current = directory.path().join("ignored");
        // This finite fixture only needs to exceed the historical 4/5-layer failure.
        // Production traversal has no corresponding maximum-depth constant.
        for depth in 1..=12 {
            current.push(format!("level-{depth}"));
            fs::create_dir_all(&current).expect("deep directory");
        }
        let leaf = current.join("binary.asset");
        fs::write(&leaf, [0_u8, 159, 146, 150]).expect("binary leaf");

        let entries = discover_project_entries(directory.path());
        let relative_leaf = leaf.strip_prefix(directory.path()).expect("relative leaf");
        assert!(entries.iter().any(|entry| entry.relative_path == relative_leaf));
        assert!(entries.iter().any(|entry| {
            entry.relative_path.components().count() >= 13
        }));
    }
}
