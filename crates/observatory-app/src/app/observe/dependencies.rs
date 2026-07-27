use std::collections::{HashMap, HashSet, VecDeque};

use observatory_domain::{Confidence, ProjectSnapshot};

use super::model::{VisualEdge, VisualGraph, VisualNode, VisualNodeKind};

pub(crate) fn build(
    snapshot: &ProjectSnapshot,
    selected_file: Option<&str>,
    depth: usize,
    show_low_confidence: bool,
    search: &str,
) -> VisualGraph {
    let query = search.trim().to_ascii_lowercase();
    let searched_file = if query.is_empty() {
        None
    } else {
        snapshot.files.iter().find(|file| {
            file.relative_path
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains(&query)
                || snapshot.symbols_in_file(&file.id).iter().any(|symbol| {
                    symbol.name.to_ascii_lowercase().contains(&query)
                        || format!("{:?}", symbol.kind)
                            .to_ascii_lowercase()
                            .contains(&query)
                })
        })
    };
    let Some(start) = searched_file
        .or_else(|| selected_file.and_then(|id| snapshot.file(id)))
        .or_else(|| snapshot.git.changes.iter().find_map(|change| {
            snapshot.files.iter().find(|file| file.relative_path == change.path)
        }))
        .or_else(|| snapshot.files.first())
    else {
        return VisualGraph::default();
    };

    let usable_edges = snapshot
        .references
        .iter()
        .filter(|edge| show_low_confidence || edge.confidence != Confidence::Low)
        .collect::<Vec<_>>();
    let mut levels = HashMap::new();
    let mut queue = VecDeque::new();
    levels.insert(start.id.clone(), 0_usize);
    queue.push_back(start.id.clone());
    while let Some(file_id) = queue.pop_front() {
        let level = levels[&file_id];
        if level >= depth.max(1) || levels.len() >= 120 {
            continue;
        }
        for edge in &usable_edges {
            let neighbor = if edge.source_file == file_id {
                edge.target_file.as_ref()
            } else if edge.target_file.as_deref() == Some(file_id.as_str()) {
                Some(&edge.source_file)
            } else {
                None
            };
            if let Some(neighbor) = neighbor {
                if !levels.contains_key(neighbor) {
                    levels.insert(neighbor.clone(), level + 1);
                    queue.push_back(neighbor.clone());
                }
            }
        }
    }

    let mut per_level: HashMap<usize, usize> = HashMap::new();
    let mut graph = VisualGraph::default();
    let mut ordered = levels.iter().collect::<Vec<_>>();
    ordered.sort_by(|(left_id, left_level), (right_id, right_level)| {
        left_level
            .cmp(right_level)
            .then_with(|| left_id.cmp(right_id))
    });
    for (file_id, level) in ordered {
        let Some(file) = snapshot.file(file_id) else {
            continue;
        };
        let index = per_level.entry(*level).or_default();
        graph.nodes.push(VisualNode {
            id: format!("file:{}", file.id),
            label: file
                .relative_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("file")
                .to_owned(),
            detail: file.relative_path.display().to_string(),
            x: *index as f32 * 250.0,
            y: *level as f32 * 108.0,
            kind: VisualNodeKind::File,
            confidence: Confidence::Exact,
            path: Some(file.relative_path.clone()),
            file_id: Some(file.id.clone()),
            symbol_id: None,
            section_id: None,
            expandable: false,
        });
        *index += 1;
    }

    let visible = levels.keys().cloned().collect::<HashSet<_>>();
    let mut unresolved_index = 0_usize;
    for edge in usable_edges {
        if !visible.contains(&edge.source_file) {
            continue;
        }
        let from = format!("file:{}", edge.source_file);
        if let Some(target) = edge.target_file.as_ref().filter(|target| visible.contains(*target)) {
            graph.edges.push(VisualEdge {
                id: Some(edge.id.clone()),
                from,
                to: format!("file:{target}"),
                label: edge.referenced_name.clone(),
                confidence: edge.confidence,
            });
        } else if edge.target_file.is_none() && unresolved_index < 30 {
            let source_level = levels.get(&edge.source_file).copied().unwrap_or_default();
            let node_id = format!("unresolved:{}", edge.id);
            graph.nodes.push(VisualNode {
                id: node_id.clone(),
                label: format!("? {}", edge.referenced_name),
                detail: format!("unresolved at line {}", edge.line),
                x: (per_level.get(&(source_level + 1)).copied().unwrap_or_default() + unresolved_index) as f32 * 250.0,
                y: (source_level + 1) as f32 * 108.0,
                kind: VisualNodeKind::Unresolved,
                confidence: edge.confidence,
                path: None,
                file_id: None,
                symbol_id: None,
                section_id: None,
                expandable: false,
            });
            graph.edges.push(VisualEdge {
                id: Some(edge.id.clone()),
                from,
                to: node_id,
                label: edge.referenced_name.clone(),
                confidence: edge.confidence,
            });
            unresolved_index += 1;
        }
    }
    graph
}
