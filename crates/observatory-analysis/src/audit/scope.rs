use std::path::{Path, PathBuf};

use observatory_domain::{
    AuditScope, FileRecord, ProjectEntryKind, ProjectSnapshot, SymbolRecord,
};

pub(super) struct ScopeData<'a> {
    pub files: Vec<&'a FileRecord>,
    pub symbols: Vec<&'a SymbolRecord>,
    pub physical_file_count: usize,
    pub snippet: Option<SnippetStats>,
}

#[derive(Debug, Clone)]
pub(super) struct SnippetStats {
    pub total_lines: usize,
    pub code_lines: usize,
    pub blank_lines: usize,
    pub comment_lines: usize,
}

pub(super) fn collect<'a>(
    snapshot: &'a ProjectSnapshot,
    scope: &AuditScope,
) -> ScopeData<'a> {
    match scope {
        AuditScope::Snippet { text, .. } => ScopeData {
            files: Vec::new(),
            symbols: Vec::new(),
            physical_file_count: 0,
            snippet: Some(snippet_stats(text)),
        },
        AuditScope::Repository => from_paths(snapshot, &[PathBuf::new()]),
        AuditScope::File { path } => from_paths(snapshot, std::slice::from_ref(path)),
        AuditScope::Folder { path } => from_paths(snapshot, std::slice::from_ref(path)),
        AuditScope::SelectedNodes { paths } => from_paths(snapshot, paths),
    }
}

fn from_paths<'a>(snapshot: &'a ProjectSnapshot, paths: &[PathBuf]) -> ScopeData<'a> {
    let files = snapshot
        .files
        .iter()
        .filter(|file| path_selected(snapshot, &file.relative_path, paths))
        .collect::<Vec<_>>();
    let selected_file_ids = files
        .iter()
        .map(|file| file.id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let symbols = snapshot
        .symbols
        .iter()
        .filter(|symbol| selected_file_ids.contains(symbol.file_id.as_str()))
        .collect::<Vec<_>>();
    let physical_file_count = snapshot
        .project_entries
        .iter()
        .filter(|entry| {
            entry.kind == ProjectEntryKind::File
                && path_selected(snapshot, &entry.relative_path, paths)
        })
        .count();
    ScopeData {
        files,
        symbols,
        physical_file_count,
        snippet: None,
    }
}

fn path_selected(snapshot: &ProjectSnapshot, candidate: &Path, paths: &[PathBuf]) -> bool {
    paths.iter().any(|path| {
        if path.as_os_str().is_empty() {
            return true;
        }
        let is_directory = snapshot.project_entries.iter().any(|entry| {
            entry.relative_path == *path && entry.kind == ProjectEntryKind::Directory
        });
        if is_directory {
            candidate.starts_with(path)
        } else {
            candidate == path
        }
    })
}

fn snippet_stats(text: &str) -> SnippetStats {
    let mut stats = SnippetStats {
        total_lines: 0,
        code_lines: 0,
        blank_lines: 0,
        comment_lines: 0,
    };
    for line in text.lines() {
        stats.total_lines += 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            stats.blank_lines += 1;
        } else if trimmed.starts_with("//")
            || trimmed.starts_with('#')
            || trimmed.starts_with("/*")
            || trimmed.starts_with('*')
        {
            stats.comment_lines += 1;
        } else {
            stats.code_lines += 1;
        }
    }
    stats
}
