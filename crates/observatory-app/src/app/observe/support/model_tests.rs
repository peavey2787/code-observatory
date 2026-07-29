use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::Arc,
};

use observatory_domain::Confidence;

use super::{
    ObservePopout, ObserveState, VisualEdge, VisualGraph, VisualNode, VisualNodeKind,
};

#[test]
fn toggling_a_directory_twice_expands_then_collapses_its_branch() {
    let mut state = ObserveState::default();
    state.toggle_directory(Path::new("src"));
    assert!(state.expanded_directories.contains(Path::new("src")));
    state.toggle_directory(Path::new("src"));
    assert!(!state.expanded_directories.contains(Path::new("src")));
}

#[test]
fn newest_expansion_requests_centering_without_refitting_everything() {
    let mut state = ObserveState::default();
    state.fit_requested = false;
    state.toggle_directory(Path::new("src"));
    assert_eq!(
        state.pending_center_branch.as_deref(),
        Some(Path::new("src"))
    );
    assert!(!state.fit_requested);
}

#[test]
fn closing_a_branch_removes_only_that_folder_and_its_descendants() {
    let mut state = ObserveState::default();
    state.expanded_directories = [
        PathBuf::new(),
        PathBuf::from("src"),
        PathBuf::from("src/app"),
        PathBuf::from("tests"),
    ]
    .into_iter()
    .collect();

    state.collapse_directory(Path::new("src"));

    assert!(state.expanded_directories.contains(Path::new("")));
    assert!(!state.expanded_directories.contains(Path::new("src")));
    assert!(!state.expanded_directories.contains(Path::new("src/app")));
    assert!(state.expanded_directories.contains(Path::new("tests")));
}

#[test]
fn control_selection_toggles_each_node_independently() {
    let mut state = ObserveState::default();
    state.toggle_multi_selection("a");
    state.toggle_multi_selection("b");
    state.toggle_multi_selection("a");
    assert_eq!(
        state.multi_selected_node_ids,
        ["b".to_owned()].into_iter().collect()
    );
}

#[test]
fn selected_subgraph_keeps_only_selected_nodes_and_internal_edges() {
    let graph = VisualGraph {
        revision: 0,
        nodes: vec![test_node("a", "a"), test_node("b", "b")],
        edges: vec![VisualEdge {
            id: None,
            from: "a".to_owned(),
            to: "b".to_owned(),
            label: "contains".to_owned(),
            confidence: Confidence::Exact,
        }],
        depth_contexts: Vec::new(),
    };
    let selected = BTreeSet::from(["a".to_owned()]);

    let filtered = graph.selected_subgraph(&selected);

    assert_eq!(filtered.nodes.len(), 1);
    assert_eq!(filtered.nodes[0].id, "a");
    assert!(filtered.nodes[0].expandable);
    assert!(filtered.edges.is_empty());
}

#[test]
fn locked_popout_reuses_its_projected_graph_until_the_source_changes() {
    let graph = Arc::new(VisualGraph {
        revision: 17,
        nodes: vec![test_node("a", "a"), test_node("child", "a/child")],
        edges: Vec::new(),
        depth_contexts: Vec::new(),
    });
    let mut popout = ObservePopout::new(
        BTreeSet::from(["a".to_owned()]),
        BTreeSet::new(),
        None,
        BTreeSet::new(),
    );

    let first = popout.projected_graph(&graph, true);
    let second = popout.projected_graph(&graph, true);

    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(first.nodes.len(), 2);
}

#[test]
fn expand_all_orders_parents_before_descendants() {
    let mut state = ObserveState::default();
    state.start_expand_all(
        [PathBuf::from("src/deep"), PathBuf::from("src")]
            .into_iter()
            .collect(),
    );

    assert!(state.advance_expansion(1));
    assert!(state.expanded_directories.contains(Path::new("src")));
    assert!(!state.expanded_directories.contains(Path::new("src/deep")));
}

#[test]
fn expand_all_advances_in_bounded_batches_and_can_be_cancelled() {
    let mut state = ObserveState::default();
    let paths = (0..120)
        .map(|index| PathBuf::from(format!("folder-{index}")))
        .collect();
    state.start_expand_all(paths);

    assert_eq!(state.expansion_progress(), Some((0, 120)));
    assert!(state.advance_expansion(48));
    assert_eq!(state.expanded_directories.len(), 48);
    assert_eq!(state.expansion_progress(), Some((48, 120)));

    state.cancel_expand_all();
    assert!(state.expansion_progress().is_none());
    assert_eq!(state.expanded_directories.len(), 48);
}

fn test_node(id: &str, path: &str) -> VisualNode {
    VisualNode {
        id: id.to_owned(),
        label: id.to_owned(),
        detail: String::new(),
        x: 0.0,
        y: 0.0,
        kind: VisualNodeKind::Directory,
        confidence: Confidence::Exact,
        path: Some(PathBuf::from(path)),
        file_id: None,
        symbol_id: None,
        section_id: None,
        expandable: true,
    }
}
