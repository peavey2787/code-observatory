use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

use observatory_domain::{
    Confidence, FileId, ProjectEntry, ProjectEntryKind, ProjectSnapshot,
};

use super::model::{VisualEdge, VisualGraph, VisualNode, VisualNodeKind};

pub(crate) fn build(
    snapshot: &ProjectSnapshot,
    focus: &Path,
    layers_shown: usize,
    search: &str,
    progressive_branch: Option<(&Path, usize)>,
) -> VisualGraph {
    match progressive_branch {
        Some((branch, visible_depth)) => {
            build_progressive(snapshot, focus, branch, visible_depth, search)
        }
        None => build_complete(snapshot, focus, layers_shown, search),
    }
}

fn build_complete(
    snapshot: &ProjectSnapshot,
    focus: &Path,
    layers_shown: usize,
    search: &str,
) -> VisualGraph {
    let mut graph = graph_with_root(snapshot, focus);
    let query = search.trim().to_ascii_lowercase();
    let entries = entry_map(snapshot);
    let indexed_files = indexed_file_map(snapshot);
    let mut levels: BTreeMap<usize, Vec<PathBuf>> = BTreeMap::new();
    let mut parents = HashMap::new();

    for entry in &snapshot.project_entries {
        if !entry.relative_path.starts_with(focus) || !entry_matches(snapshot, entry, &query) {
            continue;
        }
        let Ok(relative) = entry.relative_path.strip_prefix(focus) else {
            continue;
        };
        let components = relative.components().collect::<Vec<_>>();
        if components.is_empty() {
            continue;
        }
        let visible_components = visible_component_count(components.len(), layers_shown);
        let mut parent = focus.to_path_buf();
        for (index, component) in components.iter().take(visible_components).enumerate() {
            let mut child = parent.clone();
            child.push(component.as_os_str());
            levels.entry(index + 1).or_default().push(child.clone());
            parents.insert(child.clone(), parent.clone());
            parent = child;
        }
    }

    for paths in levels.values_mut() {
        paths.sort();
        paths.dedup();
    }
    for (level, paths) in levels {
        push_level(
            snapshot,
            &mut graph,
            level,
            paths,
            &entries,
            &indexed_files,
            &parents,
        );
    }
    graph
}

fn build_progressive(
    snapshot: &ProjectSnapshot,
    focus: &Path,
    branch: &Path,
    visible_depth: usize,
    search: &str,
) -> VisualGraph {
    let mut graph = graph_with_root(snapshot, focus);
    let query = search.trim().to_ascii_lowercase();

    for level in 1..visible_depth {
        let Some(parent) = progressive_parent_path(focus, branch, level) else {
            break;
        };
        let children = direct_children(snapshot, &parent, &query);
        if children.is_empty() {
            break;
        }
        for (index, child) in children.into_iter().enumerate() {
            let id = path_id(&child.path);
            graph.nodes.push(VisualNode {
                id: id.clone(),
                label: file_name(&child.path),
                detail: node_detail(snapshot, &child.path, child.kind),
                x: index as f32 * 250.0,
                y: level as f32 * 104.0,
                kind: visual_kind(child.kind),
                confidence: Confidence::Exact,
                path: Some(child.path.clone()),
                file_id: child.file_id,
                symbol_id: None,
            });
            graph.edges.push(VisualEdge {
                id: None,
                from: path_id(&parent),
                to: id,
                label: "contains".to_owned(),
                confidence: Confidence::Exact,
            });
        }
    }
    graph
}

fn graph_with_root(snapshot: &ProjectSnapshot, focus: &Path) -> VisualGraph {
    let mut graph = VisualGraph::default();
    graph.nodes.push(VisualNode {
        id: path_id(focus),
        label: root_label(snapshot, focus),
        detail: "project focus".to_owned(),
        x: 0.0,
        y: 0.0,
        kind: if focus.as_os_str().is_empty() {
            VisualNodeKind::Project
        } else {
            VisualNodeKind::Directory
        },
        confidence: Confidence::Exact,
        path: Some(focus.to_path_buf()),
        file_id: None,
        symbol_id: None,
    });
    graph
}

fn push_level(
    snapshot: &ProjectSnapshot,
    graph: &mut VisualGraph,
    level: usize,
    paths: Vec<PathBuf>,
    entries: &HashMap<PathBuf, &ProjectEntry>,
    indexed_files: &HashMap<PathBuf, FileId>,
    parents: &HashMap<PathBuf, PathBuf>,
) {
    for (index, path) in paths.into_iter().enumerate() {
        let kind = entries
            .get(&path)
            .map_or(ProjectEntryKind::Directory, |entry| entry.kind);
        let id = path_id(&path);
        graph.nodes.push(VisualNode {
            id: id.clone(),
            label: file_name(&path),
            detail: node_detail(snapshot, &path, kind),
            x: index as f32 * 250.0,
            y: level as f32 * 104.0,
            kind: visual_kind(kind),
            confidence: Confidence::Exact,
            path: Some(path.clone()),
            file_id: indexed_files.get(&path).cloned(),
            symbol_id: None,
        });
        let parent = parents.get(&path).cloned().unwrap_or_default();
        graph.edges.push(VisualEdge {
            id: None,
            from: path_id(&parent),
            to: id,
            label: "contains".to_owned(),
            confidence: Confidence::Exact,
        });
    }
}

#[derive(Debug)]
struct DirectChild {
    path: PathBuf,
    kind: ProjectEntryKind,
    file_id: Option<FileId>,
}

fn direct_children(snapshot: &ProjectSnapshot, parent: &Path, query: &str) -> Vec<DirectChild> {
    let entries = entry_map(snapshot);
    let indexed_files = indexed_file_map(snapshot);
    let mut children = BTreeMap::<PathBuf, DirectChild>::new();

    for entry in &snapshot.project_entries {
        if !entry.relative_path.starts_with(parent) || !entry_matches(snapshot, entry, query) {
            continue;
        }
        let Ok(relative) = entry.relative_path.strip_prefix(parent) else {
            continue;
        };
        let mut components = relative.components();
        let Some(first) = components.next() else {
            continue;
        };
        let mut child_path = parent.to_path_buf();
        child_path.push(first.as_os_str());
        let kind = entries
            .get(&child_path)
            .map_or(ProjectEntryKind::Directory, |child| child.kind);
        children.entry(child_path.clone()).or_insert_with(|| DirectChild {
            path: child_path.clone(),
            kind,
            file_id: indexed_files.get(&child_path).cloned(),
        });
    }
    children.into_values().collect()
}

fn entry_map(snapshot: &ProjectSnapshot) -> HashMap<PathBuf, &ProjectEntry> {
    snapshot
        .project_entries
        .iter()
        .map(|entry| (entry.relative_path.clone(), entry))
        .collect()
}

fn indexed_file_map(snapshot: &ProjectSnapshot) -> HashMap<PathBuf, FileId> {
    snapshot
        .files
        .iter()
        .map(|file| (file.relative_path.clone(), file.id.clone()))
        .collect()
}

fn progressive_parent_path(focus: &Path, branch: &Path, level: usize) -> Option<PathBuf> {
    let relative = branch.strip_prefix(focus).ok()?;
    let prefix_length = level.saturating_sub(1);
    if prefix_length > relative.components().count() {
        return None;
    }
    let mut parent = focus.to_path_buf();
    for component in relative.components().take(prefix_length) {
        parent.push(component.as_os_str());
    }
    Some(parent)
}

fn entry_matches(snapshot: &ProjectSnapshot, entry: &ProjectEntry, query: &str) -> bool {
    query.is_empty()
        || entry
            .relative_path
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains(query)
        || snapshot
            .files
            .iter()
            .find(|file| file.relative_path == entry.relative_path)
            .is_some_and(|file| {
                snapshot
                    .symbols_in_file(&file.id)
                    .iter()
                    .any(|symbol| symbol.name.to_ascii_lowercase().contains(query))
            })
}

fn node_detail(snapshot: &ProjectSnapshot, path: &Path, kind: ProjectEntryKind) -> String {
    if kind == ProjectEntryKind::Directory {
        return "folder".to_owned();
    }
    if let Some(file) = snapshot.files.iter().find(|file| file.relative_path == path) {
        return format!(
            "{} · {} lines",
            file.language.display_name(),
            file.total_lines
        );
    }
    snapshot
        .project_entries
        .iter()
        .find(|entry| entry.relative_path == path)
        .map_or_else(
            || "file".to_owned(),
            |entry| format!("file · {} bytes · not source-indexed", entry.size_bytes),
        )
}

fn visual_kind(kind: ProjectEntryKind) -> VisualNodeKind {
    match kind {
        ProjectEntryKind::Directory => VisualNodeKind::Directory,
        ProjectEntryKind::File => VisualNodeKind::File,
    }
}

fn root_label(snapshot: &ProjectSnapshot, focus: &Path) -> String {
    if focus.as_os_str().is_empty() {
        snapshot
            .root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("project")
            .to_owned()
    } else {
        file_name(focus)
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("?")
        .to_owned()
}

fn path_id(path: &Path) -> String {
    format!("path:{}", path.to_string_lossy())
}

fn visible_component_count(component_count: usize, layers_shown: usize) -> usize {
    component_count.min(layers_shown.max(1))
}

pub(crate) fn maximum_depth(snapshot: &ProjectSnapshot, focus: &Path) -> usize {
    snapshot
        .project_entries
        .iter()
        .filter_map(|entry| entry.relative_path.strip_prefix(focus).ok())
        .map(|relative| relative.components().count())
        .max()
        .unwrap_or(1)
        .max(1)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use observatory_domain::{
        AgentAccessMode, AffectedSurface, CoverageSummary, GitSummary, ProjectEntry,
        ProjectEntryKind, ProjectSnapshot, RepositoryMetrics,
    };

    use super::{build, maximum_depth, progressive_parent_path, visible_component_count};

    #[test]
    fn one_layer_shows_immediate_children() {
        assert_eq!(visible_component_count(4, 1), 1);
        assert_eq!(visible_component_count(4, 2), 2);
        assert_eq!(visible_component_count(4, 5), 4);
    }

    #[test]
    fn progressive_parent_follows_the_selected_branch_without_a_cap() {
        let focus = Path::new("");
        let branch = Path::new("one/two/three/four/five/six/seven");
        assert_eq!(
            progressive_parent_path(focus, branch, 8),
            Some(branch.to_path_buf())
        );
        assert_eq!(progressive_parent_path(focus, branch, 9), None);
    }

    #[test]
    fn physical_tree_reaches_beyond_source_indexing_and_four_layers() {
        let mut current = PathBuf::new();
        let mut project_entries = Vec::new();
        for depth in 1..=12 {
            current.push(format!("level-{depth}"));
            project_entries.push(ProjectEntry {
                relative_path: current.clone(),
                kind: ProjectEntryKind::Directory,
                size_bytes: 0,
            });
        }
        let mut leaf = current.clone();
        leaf.push("binary.asset");
        project_entries.push(ProjectEntry {
            relative_path: leaf.clone(),
            kind: ProjectEntryKind::File,
            size_bytes: 4_096,
        });
        let snapshot = snapshot(project_entries);

        assert_eq!(maximum_depth(&snapshot, Path::new("")), 13);
        let graph = build(&snapshot, Path::new(""), 1, "", Some((&current, 14)));
        assert!(graph.nodes.iter().any(|node| node.path.as_ref() == Some(&leaf)));
        assert!(graph.nodes.iter().any(|node| {
            node.path.as_deref() == Some(Path::new("level-1/level-2/level-3/level-4/level-5"))
        }));
    }

    fn snapshot(project_entries: Vec<ProjectEntry>) -> ProjectSnapshot {
        ProjectSnapshot {
            root: PathBuf::from("/tmp/deep-project"),
            captured_at: chrono::Utc::now(),
            scan_duration_ms: 1,
            project_entries,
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
