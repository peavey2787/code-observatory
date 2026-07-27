use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
};

use observatory_domain::{
    Confidence, FileId, ProjectEntry, ProjectEntryKind, ProjectSnapshot,
};

use super::model::{
    VisualDepthContext, VisualEdge, VisualGraph, VisualNode, VisualNodeKind,
};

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
        let anchor = complete_level_anchor(focus, level, &paths, &parents);
        graph.depth_contexts.push(depth_context(
            snapshot,
            level + 1,
            level as f32 * 104.0,
            anchor,
            false,
            level_is_terminal(snapshot, &paths),
        ));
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
        let child_paths = children
            .iter()
            .map(|child| child.path.clone())
            .collect::<Vec<_>>();
        graph.depth_contexts.push(depth_context(
            snapshot,
            level + 1,
            level as f32 * 104.0,
            Some(parent.clone()),
            false,
            level_is_terminal(snapshot, &child_paths),
        ));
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
    graph.depth_contexts.push(depth_context(
        snapshot,
        1,
        0.0,
        Some(focus.to_path_buf()),
        true,
        !has_direct_children(snapshot, focus),
    ));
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

fn complete_level_anchor(
    focus: &Path,
    level: usize,
    paths: &[PathBuf],
    parents: &HashMap<PathBuf, PathBuf>,
) -> Option<PathBuf> {
    if level == 1 {
        return Some(focus.to_path_buf());
    }
    let unique = paths
        .iter()
        .filter_map(|path| parents.get(path))
        .cloned()
        .collect::<HashSet<_>>();
    if unique.len() == 1 {
        unique.into_iter().next()
    } else {
        None
    }
}

fn depth_context(
    snapshot: &ProjectSnapshot,
    depth: usize,
    y: f32,
    folder_path: Option<PathBuf>,
    is_first_band: bool,
    terminal: bool,
) -> VisualDepthContext {
    let default_name = folder_path.as_deref().map_or_else(
        || "Multiple folders".to_owned(),
        |path| {
            if is_first_band && path.as_os_str().is_empty() {
                "Root".to_owned()
            } else {
                root_label(snapshot, path)
            }
        },
    );
    let default_description = folder_path.as_deref().map_or_else(
        || "This band contains children from multiple parent folders".to_owned(),
        |path| {
            if is_first_band {
                if path.as_os_str().is_empty() {
                    "Current project root".to_owned()
                } else {
                    format!("Focused folder · {}", path.display())
                }
            } else if path.as_os_str().is_empty() {
                format!("Contents of {}", root_label(snapshot, path))
            } else {
                format!("Contents of {}", path.display())
            }
        },
    );
    VisualDepthContext {
        y: y.round() as i32,
        depth,
        folder_path,
        default_name,
        default_description,
        terminal,
    }
}

fn level_is_terminal(snapshot: &ProjectSnapshot, paths: &[PathBuf]) -> bool {
    !paths.iter().any(|path| has_direct_children(snapshot, path))
}

fn has_direct_children(snapshot: &ProjectSnapshot, path: &Path) -> bool {
    snapshot.project_entries.iter().any(|entry| {
        entry
            .relative_path
            .parent()
            .is_some_and(|parent| parent == path)
    })
}

#[cfg(test)]
#[path = "support/topology_tests.rs"]
mod tests;
