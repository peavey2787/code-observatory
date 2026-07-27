use std::collections::{HashMap, HashSet};

use observatory_domain::{Confidence, ProjectSnapshot, SymbolKind, SymbolRecord};

use super::model::{VisualEdge, VisualGraph, VisualNode, VisualNodeKind};

pub(crate) fn build(
    snapshot: &ProjectSnapshot,
    selected_file: Option<&str>,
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
    let Some(file) = searched_file
        .or_else(|| selected_file.and_then(|id| snapshot.file(id)))
        .or_else(|| snapshot.files.first())
    else {
        return VisualGraph::default();
    };

    let file_node = format!("file:{}", file.id);
    let mut graph = VisualGraph::default();
    graph.nodes.push(VisualNode {
        id: file_node.clone(),
        label: file
            .relative_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("file")
            .to_owned(),
        detail: file.relative_path.display().to_string(),
        x: 0.0,
        y: 108.0,
        kind: VisualNodeKind::File,
        confidence: Confidence::Exact,
        path: Some(file.relative_path.clone()),
        file_id: Some(file.id.clone()),
        symbol_id: None,
        section_id: None,
        expandable: false,
    });

    let all_local = snapshot.symbols_in_file(&file.id);
    let file_path_matches = !query.is_empty()
        && file
            .relative_path
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains(&query);
    let visible_local = visible_local_symbols(
        &all_local,
        if file_path_matches { "" } else { search },
    );
    let search_active = !search.trim().is_empty() && !file_path_matches;
    let visible_local_ids = visible_local
        .iter()
        .map(|symbol| symbol.id.as_str())
        .collect::<HashSet<_>>();
    let mut node_ids = HashSet::from([file_node.clone()]);
    let mut local_level_counts: HashMap<usize, usize> = HashMap::new();

    for symbol in visible_local {
        let parent = nearest_container(symbol, &all_local, &visible_local_ids);
        let level = containment_level(symbol, &all_local, &visible_local_ids);
        let index = local_level_counts.entry(level).or_default();
        let node_id = symbol_node_id(&symbol.id);
        graph.nodes.push(symbol_node(
            snapshot,
            symbol,
            *index as f32 * 250.0,
            (level + 1) as f32 * 108.0,
        ));
        node_ids.insert(node_id.clone());
        *index += 1;
        graph.edges.push(VisualEdge {
            id: None,
            from: parent
                .map(|parent| symbol_node_id(&parent.id))
                .unwrap_or_else(|| file_node.clone()),
            to: node_id,
            label: "contains".to_owned(),
            confidence: Confidence::Exact,
        });
    }

    let local_bottom_y = (local_level_counts.keys().copied().max().unwrap_or(1) + 3) as f32 * 108.0;
    let mut placement = PlacementCounters::new(local_bottom_y);
    for edge in snapshot
        .references
        .iter()
        .filter(|edge| show_low_confidence || edge.confidence != Confidence::Low)
        .filter(|edge| edge.source_file == file.id || edge.target_file.as_deref() == Some(file.id.as_str()))
    {
        let touches_visible_local = edge
            .source_symbol
            .as_deref()
            .is_some_and(|id| visible_local_ids.contains(id))
            || edge
                .target_symbol
                .as_deref()
                .is_some_and(|id| visible_local_ids.contains(id));
        if !touches_visible_local && search_active {
            continue;
        }

        let from = if let Some(source_id) = edge.source_symbol.as_deref() {
            ensure_symbol_node(
                snapshot,
                &mut graph,
                &mut node_ids,
                source_id,
                edge.source_file != file.id,
                true,
                &mut placement,
            )
        } else {
            ensure_file_node(
                snapshot,
                &mut graph,
                &mut node_ids,
                &edge.source_file,
                true,
                &mut placement,
            )
        };

        let to = if let Some(target_symbol) = edge.target_symbol.as_deref() {
            Some(ensure_symbol_node(
                snapshot,
                &mut graph,
                &mut node_ids,
                target_symbol,
                edge.target_file.as_deref() != Some(file.id.as_str()),
                false,
                &mut placement,
            ))
        } else if let Some(target_file) = edge.target_file.as_deref() {
            Some(ensure_file_node(
                snapshot,
                &mut graph,
                &mut node_ids,
                target_file,
                false,
                &mut placement,
            ))
        } else if placement.unresolved < 40 {
            let node_id = format!("unresolved:{}", edge.id);
            if node_ids.insert(node_id.clone()) {
                graph.nodes.push(VisualNode {
                    id: node_id.clone(),
                    label: format!("? {}", edge.referenced_name),
                    detail: format!("unresolved at line {}", edge.line),
                    x: placement.outgoing as f32 * 250.0,
                    y: placement.outgoing_y,
                    kind: VisualNodeKind::Unresolved,
                    confidence: edge.confidence,
                    path: None,
                    file_id: None,
                    symbol_id: None,
                    section_id: None,
                    expandable: false,
                });
                placement.outgoing += 1;
                placement.unresolved += 1;
            }
            Some(node_id)
        } else {
            None
        };

        if let Some(to) = to {
            graph.edges.push(VisualEdge {
                id: Some(edge.id.clone()),
                from,
                to,
                label: edge.referenced_name.clone(),
                confidence: edge.confidence,
            });
        }
    }

    graph
}

fn visible_local_symbols<'a>(
    all_symbols: &[&'a SymbolRecord],
    search: &str,
) -> Vec<&'a SymbolRecord> {
    let query = search.trim().to_ascii_lowercase();
    let mut visible_ids = HashSet::new();
    if query.is_empty() {
        visible_ids.extend(all_symbols.iter().map(|symbol| symbol.id.as_str()));
    } else {
        for symbol in all_symbols {
            if symbol.name.to_ascii_lowercase().contains(&query)
                || format!("{:?}", symbol.kind).to_ascii_lowercase().contains(&query)
            {
                visible_ids.insert(symbol.id.as_str());
                for candidate in all_symbols {
                    if is_container(candidate.kind)
                        && candidate.range.start_line <= symbol.range.start_line
                        && candidate.range.end_line >= symbol.range.end_line
                    {
                        visible_ids.insert(candidate.id.as_str());
                    }
                }
            }
        }
    }
    all_symbols
        .iter()
        .copied()
        .filter(|symbol| visible_ids.contains(symbol.id.as_str()))
        .take(250)
        .collect()
}

fn nearest_container<'a>(
    symbol: &SymbolRecord,
    all_symbols: &[&'a SymbolRecord],
    visible_ids: &HashSet<&str>,
) -> Option<&'a SymbolRecord> {
    all_symbols
        .iter()
        .copied()
        .filter(|candidate| {
            candidate.id != symbol.id
                && visible_ids.contains(candidate.id.as_str())
                && is_container(candidate.kind)
        })
        .filter(|candidate| {
            candidate.range.start_line <= symbol.range.start_line
                && candidate.range.end_line >= symbol.range.end_line
                && (candidate.range.start_line < symbol.range.start_line
                    || candidate.range.end_line > symbol.range.end_line)
        })
        .min_by_key(|candidate| candidate.line_count)
}

fn containment_level(
    symbol: &SymbolRecord,
    all_symbols: &[&SymbolRecord],
    visible_ids: &HashSet<&str>,
) -> usize {
    let mut level = 1_usize;
    let mut current = symbol;
    let mut visited = HashSet::new();
    while let Some(parent) = nearest_container(current, all_symbols, visible_ids) {
        if !visited.insert(parent.id.as_str()) {
            break;
        }
        level += 1;
        current = parent;
        if level >= 12 {
            break;
        }
    }
    level
}

struct PlacementCounters {
    incoming: usize,
    outgoing: usize,
    unresolved: usize,
    outgoing_y: f32,
}

impl PlacementCounters {
    const fn new(outgoing_y: f32) -> Self {
        Self {
            incoming: 0,
            outgoing: 0,
            unresolved: 0,
            outgoing_y,
        }
    }
}

fn ensure_symbol_node(
    snapshot: &ProjectSnapshot,
    graph: &mut VisualGraph,
    node_ids: &mut HashSet<String>,
    symbol_id: &str,
    external: bool,
    incoming: bool,
    placement: &mut PlacementCounters,
) -> String {
    let node_id = symbol_node_id(symbol_id);
    if !node_ids.insert(node_id.clone()) {
        return node_id;
    }
    if let Some(symbol) = snapshot.symbols.iter().find(|symbol| symbol.id == symbol_id) {
        let (x, y) = if external && incoming {
            let x = placement.incoming as f32 * 250.0;
            placement.incoming += 1;
            (x, 0.0)
        } else {
            let x = placement.outgoing as f32 * 250.0;
            placement.outgoing += 1;
            (x, placement.outgoing_y)
        };
        graph.nodes.push(symbol_node(snapshot, symbol, x, y));
    }
    node_id
}

fn ensure_file_node(
    snapshot: &ProjectSnapshot,
    graph: &mut VisualGraph,
    node_ids: &mut HashSet<String>,
    file_id: &str,
    incoming: bool,
    placement: &mut PlacementCounters,
) -> String {
    let node_id = format!("file:{file_id}");
    if !node_ids.insert(node_id.clone()) {
        return node_id;
    }
    if let Some(file) = snapshot.file(file_id) {
        graph.nodes.push(VisualNode {
            id: node_id.clone(),
            label: file
                .relative_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("file")
                .to_owned(),
            detail: file.relative_path.display().to_string(),
            x: if incoming {
                placement.incoming as f32 * 250.0
            } else {
                placement.outgoing as f32 * 250.0
            },
            y: if incoming { 0.0 } else { placement.outgoing_y },
            kind: VisualNodeKind::File,
            confidence: Confidence::Exact,
            path: Some(file.relative_path.clone()),
            file_id: Some(file.id.clone()),
            symbol_id: None,
            section_id: None,
            expandable: false,
        });
        if incoming {
            placement.incoming += 1;
        } else {
            placement.outgoing += 1;
        }
    }
    node_id
}

fn symbol_node(
    snapshot: &ProjectSnapshot,
    symbol: &SymbolRecord,
    x: f32,
    y: f32,
) -> VisualNode {
    VisualNode {
        id: symbol_node_id(&symbol.id),
        label: symbol.name.clone(),
        detail: format!(
            "{:?} · {} · L{}–{}",
            symbol.kind,
            snapshot
                .file(&symbol.file_id)
                .map(|file| file.relative_path.display().to_string())
                .unwrap_or_else(|| "unknown file".to_owned()),
            symbol.range.start_line,
            symbol.range.end_line,
        ),
        x,
        y,
        kind: if is_container(symbol.kind) {
            VisualNodeKind::Container
        } else {
            VisualNodeKind::Symbol
        },
        confidence: Confidence::Exact,
        path: snapshot
            .file(&symbol.file_id)
            .map(|file| file.relative_path.clone()),
        file_id: Some(symbol.file_id.clone()),
        symbol_id: Some(symbol.id.clone()),
        section_id: None,
        expandable: false,
    }
}

fn symbol_node_id(symbol_id: &str) -> String {
    format!("symbol:{symbol_id}")
}

const fn is_container(kind: SymbolKind) -> bool {
    matches!(
        kind,
        SymbolKind::Class
            | SymbolKind::Struct
            | SymbolKind::Interface
            | SymbolKind::Trait
            | SymbolKind::Enum
            | SymbolKind::Module
    )
}
