use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

use observatory_domain::{Confidence, ProjectSnapshot};

use super::model::{VisualEdge, VisualGraph, VisualNode, VisualNodeKind};

pub(crate) fn build(
    snapshot: &ProjectSnapshot,
    focus: &Path,
    depth: usize,
    search: &str,
) -> VisualGraph {
    let mut graph = VisualGraph::default();
    let root_id = path_id(focus);
    graph.nodes.push(VisualNode {
        id: root_id.clone(),
        label: if focus.as_os_str().is_empty() {
            snapshot
                .root
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("project")
                .to_owned()
        } else {
            focus
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("project")
                .to_owned()
        },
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

    let query = search.trim().to_ascii_lowercase();
    let mut levels: BTreeMap<usize, Vec<PathBuf>> = BTreeMap::new();
    let mut kinds = HashMap::new();
    let mut file_ids = HashMap::new();
    let mut parents = HashMap::new();

    for file in &snapshot.files {
        if !file.relative_path.starts_with(focus) {
            continue;
        }
        let path_matches = query.is_empty()
            || file
                .relative_path
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains(&query)
            || snapshot
                .symbols_in_file(&file.id)
                .iter()
                .any(|symbol| symbol.name.to_ascii_lowercase().contains(&query));
        if !path_matches {
            continue;
        }
        let Ok(relative) = file.relative_path.strip_prefix(focus) else {
            continue;
        };
        let components = relative.components().collect::<Vec<_>>();
        if components.is_empty() {
            continue;
        }
        let visible_components = visible_component_count(components.len(), depth);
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
        for (index, path) in paths.into_iter().enumerate() {
            let kind = kinds.get(&path).copied().unwrap_or(VisualNodeKind::Directory);
            let id = path_id(&path);
            let label = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("?")
                .to_owned();
            let detail = match kind {
                VisualNodeKind::File => snapshot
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
                    ),
                _ => "folder".to_owned(),
            };
            graph.nodes.push(VisualNode {
                id: id.clone(),
                label,
                detail,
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
    graph
}

fn path_id(path: &Path) -> String {
    format!("path:{}", path.to_string_lossy())
}

fn visible_component_count(component_count: usize, depth: usize) -> usize {
    component_count.min(depth.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::visible_component_count;

    #[test]
    fn depth_one_shows_only_the_project_root() {
        assert_eq!(visible_component_count(4, 1), 0);
        assert_eq!(visible_component_count(4, 2), 1);
        assert_eq!(visible_component_count(4, 5), 4);
    }
}

pub(crate) fn maximum_depth(snapshot: &ProjectSnapshot, focus: &Path) -> usize {
    snapshot
        .files
        .iter()
        .filter_map(|file| file.relative_path.strip_prefix(focus).ok())
        .map(|relative| relative.components().count().saturating_add(1))
        .max()
        .unwrap_or(1)
        .clamp(1, 64)
}
