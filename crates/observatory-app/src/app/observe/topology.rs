use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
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
    expanded_directories: &BTreeSet<PathBuf>,
    search: &str,
) -> VisualGraph {
    let mut graph = graph_with_root(snapshot, focus);
    let query = search.trim().to_ascii_lowercase();
    let mut queue = VecDeque::new();
    if expanded_directories.contains(focus) {
        queue.push_back((focus.to_path_buf(), 2));
    }

    while let Some((parent, depth)) = queue.pop_front() {
        let children = direct_children(snapshot, &parent, &query);
        if children.is_empty() {
            continue;
        }
        let section_id = child_section_id(&parent);
        graph.depth_contexts.push(depth_context(
            snapshot,
            section_id.clone(),
            depth,
            Some(parent.clone()),
            Some(path_id(&parent)),
            false,
            !children
                .iter()
                .any(|child| child.kind == ProjectEntryKind::Directory),
        ));
        for (index, child) in children.into_iter().enumerate() {
            let id = path_id(&child.path);
            let expandable = child.kind == ProjectEntryKind::Directory
                && has_direct_children(snapshot, &child.path);
            graph.nodes.push(VisualNode {
                id: id.clone(),
                label: file_name(&child.path),
                detail: node_detail(snapshot, &child.path, child.kind),
                x: index as f32 * 250.0,
                y: (depth.saturating_sub(1)) as f32 * 104.0,
                kind: visual_kind(child.kind),
                confidence: Confidence::Exact,
                path: Some(child.path.clone()),
                file_id: child.file_id,
                symbol_id: None,
                section_id: Some(section_id.clone()),
                expandable,
            });
            graph.edges.push(VisualEdge {
                id: None,
                from: path_id(&parent),
                to: id,
                label: "contains".to_owned(),
                confidence: Confidence::Exact,
            });
            if expandable && expanded_directories.contains(&child.path) {
                queue.push_back((child.path, depth.saturating_add(1)));
            }
        }
    }
    graph
}

pub(crate) fn all_expandable_directories(
    snapshot: &ProjectSnapshot,
    focus: &Path,
) -> BTreeSet<PathBuf> {
    let mut expanded = BTreeSet::new();
    if has_direct_children(snapshot, focus) {
        expanded.insert(focus.to_path_buf());
    }
    for entry in &snapshot.project_entries {
        if entry.kind == ProjectEntryKind::Directory
            && entry.relative_path.starts_with(focus)
            && has_direct_children(snapshot, &entry.relative_path)
        {
            expanded.insert(entry.relative_path.clone());
        }
    }
    expanded
}

#[cfg(test)]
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

fn graph_with_root(snapshot: &ProjectSnapshot, focus: &Path) -> VisualGraph {
    let mut graph = VisualGraph::default();
    let root_section = root_section_id(focus);
    let expandable = has_direct_children(snapshot, focus);
    graph.nodes.push(VisualNode {
        id: path_id(focus),
        label: root_label(snapshot, focus),
        detail: if expandable {
            "project focus · click to expand".to_owned()
        } else {
            "project focus · no children".to_owned()
        },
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
        section_id: Some(root_section.clone()),
        expandable,
    });
    graph.depth_contexts.push(depth_context(
        snapshot,
        root_section,
        1,
        Some(focus.to_path_buf()),
        None,
        true,
        !expandable,
    ));
    graph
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
        return if has_direct_children(snapshot, path) {
            "folder · click to expand or collapse".to_owned()
        } else {
            "folder · empty".to_owned()
        };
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

fn root_section_id(focus: &Path) -> String {
    format!("topology-root:{}", focus.to_string_lossy())
}

fn child_section_id(parent: &Path) -> String {
    format!("topology-children:{}", parent.to_string_lossy())
}

fn depth_context(
    snapshot: &ProjectSnapshot,
    id: String,
    depth: usize,
    folder_path: Option<PathBuf>,
    anchor_node_id: Option<String>,
    is_first_band: bool,
    terminal: bool,
) -> VisualDepthContext {
    let default_name = folder_path.as_deref().map_or_else(
        || "Depth".to_owned(),
        |path| {
            if is_first_band && path.as_os_str().is_empty() {
                "Root".to_owned()
            } else {
                root_label(snapshot, path)
            }
        },
    );
    let default_description = folder_path.as_deref().map_or_else(
        || "Project topology branch".to_owned(),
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
        id,
        y: (depth.saturating_sub(1) as f32 * 104.0).round() as i32,
        depth,
        folder_path,
        anchor_node_id,
        default_name,
        default_description,
        terminal,
    }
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
