use std::{collections::HashMap, path::PathBuf};

use eframe::egui::Vec2;
use observatory_domain::Confidence;

use super::{build, fitting_columns, wrap_text};
use crate::app::observe::model::{
    VisualDepthContext, VisualGraph, VisualNode, VisualNodeKind,
};

#[test]
fn responsive_levels_wrap_to_the_available_width() {
    assert_eq!(fitting_columns(220.0, 220.0), 1);
    assert_eq!(fitting_columns(470.0, 220.0), 2);
    assert_eq!(fitting_columns(720.0, 220.0), 3);
}

#[test]
fn long_unbroken_names_wrap_instead_of_escaping_nodes() {
    let lines = wrap_text("an-extremely-long-file-name-without-spaces.rs", 12, 8);
    assert!(lines.len() > 1);
    assert!(lines.iter().all(|line| line.chars().count() <= 12));
}

#[test]
fn folders_and_readmes_are_grouped_first_at_every_depth() {
    let graph = VisualGraph {
        revision: 0,
        nodes: vec![
            node("rust", "main.rs", VisualNodeKind::File, "main.rs", None),
            node("readme", "README.md", VisualNodeKind::File, "README.md", None),
            node("folder", "src", VisualNodeKind::Directory, "src", None),
        ],
        edges: Vec::new(),
        depth_contexts: Vec::new(),
    };
    let layout = build(900.0, &graph, &[], &[], &HashMap::new());
    let folder = layout.nodes["folder"].rect.left();
    let readme = layout.nodes["readme"].rect.left();
    let rust = layout.nodes["rust"].rect.left();
    assert!(folder < readme && readme < rust);
}

#[test]
fn child_branches_open_to_the_right_and_stack_by_parent() {
    let graph = VisualGraph {
        revision: 0,
        nodes: vec![
            node("root", "project", VisualNodeKind::Project, "", Some("root")),
            node("path:a", "a", VisualNodeKind::Directory, "a", Some("children:root")),
            node("path:b", "b", VisualNodeKind::Directory, "b", Some("children:root")),
            node(
                "a-child",
                "alpha.rs",
                VisualNodeKind::File,
                "a/alpha.rs",
                Some("children:a"),
            ),
            node(
                "b-child",
                "beta.rs",
                VisualNodeKind::File,
                "b/beta.rs",
                Some("children:b"),
            ),
        ],
        edges: Vec::new(),
        depth_contexts: vec![
            context("root", 1, "", None),
            context("children:root", 2, "", Some("root")),
            context("children:a", 3, "a", Some("path:a")),
            context("children:b", 3, "b", Some("path:b")),
        ],
    };
    let layout = build(900.0, &graph, &[], &[], &HashMap::new());
    let root_band = layout.bands.iter().find(|band| band.depth == 1).unwrap();
    let depth_two = layout.bands.iter().find(|band| band.depth == 2).unwrap();
    let depth_three = layout
        .bands
        .iter()
        .filter(|band| band.depth == 3)
        .collect::<Vec<_>>();

    assert!(root_band.rect.right() < depth_two.rect.left());
    assert!(depth_two.rect.right() < depth_three[0].rect.left());
    assert_eq!(depth_three[0].rect.left(), depth_three[1].rect.left());
    assert!(depth_three[0].rect.bottom() < depth_three[1].rect.top());
}

#[test]
fn manual_branch_offsets_move_only_the_target_section() {
    let graph = VisualGraph {
        revision: 0,
        nodes: vec![
            node("root", "project", VisualNodeKind::Project, "", Some("root")),
            node("path:a", "a", VisualNodeKind::Directory, "a", Some("children:root")),
        ],
        edges: Vec::new(),
        depth_contexts: vec![
            context("root", 1, "", None),
            context("children:root", 2, "", Some("root")),
        ],
    };
    let automatic = build(900.0, &graph, &[], &[], &HashMap::new());
    let mut offsets = HashMap::new();
    offsets.insert("children:root".to_owned(), Vec2::new(45.0, 30.0));
    let moved = build(900.0, &graph, &[], &[], &offsets);
    let automatic_child = automatic
        .bands
        .iter()
        .find(|band| band.section_id.as_deref() == Some("children:root"))
        .unwrap();
    let moved_child = moved
        .bands
        .iter()
        .find(|band| band.section_id.as_deref() == Some("children:root"))
        .unwrap();
    assert_eq!(
        moved_child.rect.min,
        automatic_child.rect.min + Vec2::new(45.0, 30.0)
    );
}

fn node(
    id: &str,
    label: &str,
    kind: VisualNodeKind,
    path: &str,
    section_id: Option<&str>,
) -> VisualNode {
    VisualNode {
        id: id.to_owned(),
        label: label.to_owned(),
        detail: String::new(),
        x: 0.0,
        y: 1.0,
        kind,
        confidence: Confidence::Exact,
        path: Some(PathBuf::from(path)),
        file_id: None,
        symbol_id: None,
        section_id: section_id.map(str::to_owned),
        expandable: false,
    }
}

fn context(
    id: &str,
    depth: usize,
    path: &str,
    anchor_node_id: Option<&str>,
) -> VisualDepthContext {
    VisualDepthContext {
        id: id.to_owned(),
        y: (depth as i32 - 1) * 104,
        depth,
        folder_path: Some(PathBuf::from(path)),
        anchor_node_id: anchor_node_id.map(str::to_owned),
        default_name: path.to_owned(),
        default_description: format!("Contents of {path}"),
        terminal: true,
    }
}
