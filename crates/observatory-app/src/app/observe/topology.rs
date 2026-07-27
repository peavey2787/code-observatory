use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

use observatory_domain::{Confidence, FileId, ProjectSnapshot};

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
    let mut levels: BTreeMap<usize, Vec<PathBuf>> = BTreeMap::new();
    let mut kinds = HashMap::new();
    let mut file_ids = HashMap::new();
    let mut parents = HashMap::new();

    for file in &snapshot.files {
        if !file.relative_path.starts_with(focus) || !file_matches(snapshot, file, &query) {
            continue;
        }
        let Ok(relative) = file.relative_path.strip_prefix(focus) else {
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
            let level = index + 1;
            let is_file = index + 1 == components.len();
            levels.entry(level).or_default().push(child.clone());
            kinds.insert(
                child.clone(),
                if is_file {
                    VisualNodeKind::File
                } else {
                    VisualNodeKind::Directory
                },
            );
            parents.insert(child.clone(), parent.clone());
            if is_file {
                file_ids.insert(child.clone(), file.id.clone());
            }
            parent = child;
        }
    }

    for paths in levels.values_mut() {
        paths.sort();
        paths.dedup();
    }
    for (level, paths) in levels {
        push_level(snapshot, &mut graph, level, paths, &kinds, &file_ids, &parents);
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
                kind: child.kind,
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
    kinds: &HashMap<PathBuf, VisualNodeKind>,
    file_ids: &HashMap<PathBuf, FileId>,
    parents: &HashMap<PathBuf, PathBuf>,
) {
    for (index, path) in paths.into_iter().enumerate() {
        let kind = kinds
            .get(&path)
            .copied()
            .unwrap_or(VisualNodeKind::Directory);
        let id = path_id(&path);
        graph.nodes.push(VisualNode {
            id: id.clone(),
            label: file_name(&path),
            detail: node_detail(snapshot, &path, kind),
            x: index as f32 * 250.0,
            y: level as f32 * 104.0,
            kind,
            confidence: Confidence::Exact,
            path: Some(path.clone()),
            file_id: file_ids.get(&path).cloned(),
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
    kind: VisualNodeKind,
    file_id: Option<FileId>,
}

fn direct_children(snapshot: &ProjectSnapshot, parent: &Path, query: &str) -> Vec<DirectChild> {
    let mut children = BTreeMap::<PathBuf, DirectChild>::new();
    for file in &snapshot.files {
        if !file.relative_path.starts_with(parent) || !file_matches(snapshot, file, query) {
            continue;
        }
        let Ok(relative) = file.relative_path.strip_prefix(parent) else {
            continue;
        };
        let mut components = relative.components();
        let Some(first) = components.next() else {
            continue;
        };
        let mut child_path = parent.to_path_buf();
        child_path.push(first.as_os_str());
        let is_file = components.next().is_none();
        let child = DirectChild {
            path: child_path.clone(),
            kind: if is_file {
                VisualNodeKind::File
            } else {
                VisualNodeKind::Directory
            },
            file_id: is_file.then(|| file.id.clone()),
        };
        if let Some(existing) = children.get_mut(&child_path) {
            if existing.kind != VisualNodeKind::File {
                existing.kind = child.kind;
                existing.file_id = child.file_id;
            }
        } else {
            children.insert(child_path, child);
        }
    }
    children.into_values().collect()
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

fn file_matches(
    snapshot: &ProjectSnapshot,
    file: &observatory_domain::FileRecord,
    query: &str,
) -> bool {
    query.is_empty()
        || file
            .relative_path
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains(query)
        || snapshot
            .symbols_in_file(&file.id)
            .iter()
            .any(|symbol| symbol.name.to_ascii_lowercase().contains(query))
}

fn node_detail(snapshot: &ProjectSnapshot, path: &Path, kind: VisualNodeKind) -> String {
    if kind != VisualNodeKind::File {
        return "folder".to_owned();
    }
    snapshot
        .files
        .iter()
        .find(|file| file.relative_path == path)
        .map_or_else(
            || "file".to_owned(),
            |file| {
                format!(
                    "{} · {} lines",
                    file.language.display_name(),
                    file.total_lines
                )
            },
        )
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
        .files
        .iter()
        .filter_map(|file| file.relative_path.strip_prefix(focus).ok())
        .map(|relative| relative.components().count())
        .max()
        .unwrap_or(1)
        .max(1)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{progressive_parent_path, visible_component_count};

    #[test]
    fn one_layer_shows_immediate_children() {
        assert_eq!(visible_component_count(4, 1), 1);
        assert_eq!(visible_component_count(4, 2), 2);
        assert_eq!(visible_component_count(4, 5), 4);
    }

    #[test]
    fn changing_a_branch_replaces_the_next_level_parent() {
        assert_eq!(
            progressive_parent_path(Path::new(""), Path::new("src/gui"), 2),
            Some(Path::new("src").to_path_buf())
        );
        assert_eq!(
            progressive_parent_path(Path::new(""), Path::new("tests/gui"), 2),
            Some(Path::new("tests").to_path_buf())
        );
    }
}
