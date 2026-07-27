use std::{collections::BTreeSet, path::{Path, PathBuf}};

use observatory_domain::{
    AgentAccessMode, AffectedSurface, CoverageSummary, GitSummary, ProjectEntry,
    ProjectEntryKind, ProjectSnapshot, RepositoryMetrics,
};

use super::{all_expandable_directories, build, maximum_depth};

#[test]
fn physical_tree_reaches_beyond_source_indexing_and_four_layers() {
    let mut current = PathBuf::new();
    let mut project_entries = Vec::new();
    // This finite fixture only needs to exceed the historical 4/5-layer failure.
    // Production traversal has no corresponding maximum-depth constant.
    for depth in 1..=12 {
        current.push(format!("level-{depth}"));
        project_entries.push(directory_path(current.clone()));
    }
    let mut leaf = current.clone();
    leaf.push("binary.asset");
    project_entries.push(ProjectEntry {
        relative_path: leaf.clone(),
        kind: ProjectEntryKind::File,
        size_bytes: 4_096,
    });
    let snapshot = snapshot(project_entries);
    let expanded = all_expandable_directories(&snapshot, Path::new(""));

    assert_eq!(maximum_depth(&snapshot, Path::new("")), 13);
    let graph = build(&snapshot, Path::new(""), &expanded, "");
    assert!(graph.nodes.iter().any(|node| node.path.as_ref() == Some(&leaf)));
    assert!(graph.nodes.iter().any(|node| {
        node.path.as_deref() == Some(Path::new("level-1/level-2/level-3/level-4/level-5"))
    }));
}

#[test]
fn collapsed_root_shows_only_the_root_node() {
    let snapshot = snapshot(vec![directory("src"), file("src/main.rs")]);
    let graph = build(&snapshot, Path::new(""), &BTreeSet::new(), "");
    assert_eq!(graph.nodes.len(), 1);
    assert_eq!(graph.depth_contexts.len(), 1);
    assert_eq!(graph.depth_contexts[0].default_name, "Root");
}

#[test]
fn each_expanded_parent_owns_a_separate_section_at_the_same_depth() {
    let snapshot = snapshot(vec![
        directory("a"),
        directory("b"),
        file("a/alpha.rs"),
        file("b/beta.rs"),
    ]);
    let expanded = BTreeSet::from([
        PathBuf::new(),
        PathBuf::from("a"),
        PathBuf::from("b"),
    ]);
    let graph = build(&snapshot, Path::new(""), &expanded, "");
    let depth_three = graph
        .depth_contexts
        .iter()
        .filter(|context| context.depth == 3)
        .collect::<Vec<_>>();
    assert_eq!(depth_three.len(), 2);
    assert_eq!(depth_three[0].folder_path.as_deref(), Some(Path::new("a")));
    assert_eq!(depth_three[1].folder_path.as_deref(), Some(Path::new("b")));
    assert_ne!(depth_three[0].id, depth_three[1].id);
}

#[test]
fn focused_subfolder_replaces_root_depth_metadata() {
    let snapshot = snapshot(vec![directory("src"), file("src/main.rs")]);
    let graph = build(
        &snapshot,
        Path::new("src"),
        &BTreeSet::new(),
        "",
    );
    assert_eq!(graph.depth_contexts[0].default_name, "src");
    assert_eq!(
        graph.depth_contexts[0].folder_path.as_deref(),
        Some(Path::new("src"))
    );
}

fn directory(path: &str) -> ProjectEntry {
    directory_path(PathBuf::from(path))
}

fn directory_path(path: PathBuf) -> ProjectEntry {
    ProjectEntry {
        relative_path: path,
        kind: ProjectEntryKind::Directory,
        size_bytes: 0,
    }
}

fn file(path: &str) -> ProjectEntry {
    ProjectEntry {
        relative_path: PathBuf::from(path),
        kind: ProjectEntryKind::File,
        size_bytes: 1,
    }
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
