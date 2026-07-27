use std::path::PathBuf;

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
        nodes: vec![
            node("rust", "main.rs", VisualNodeKind::File, "main.rs", None),
            node("readme", "README.md", VisualNodeKind::File, "README.md", None),
            node("folder", "src", VisualNodeKind::Directory, "src", None),
        ],
        edges: Vec::new(),
        depth_contexts: Vec::new(),
    };
    let layout = build(900.0, &graph, &[], &[]);
    let folder = layout.nodes["folder"].rect.left();
    let readme = layout.nodes["readme"].rect.left();
    let rust = layout.nodes["rust"].rect.left();
    assert!(folder < readme && readme < rust);
}

#[test]
fn sibling_parent_branches_get_independent_horizontal_bands() {
    let graph = VisualGraph {
        nodes: vec![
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
            context("children:a", 3, "a"),
            context("children:b", 3, "b"),
        ],
    };
    let layout = build(900.0, &graph, &[], &[]);
    assert_eq!(layout.bands.len(), 2);
    assert_eq!(layout.bands[0].depth, 3);
    assert_eq!(layout.bands[1].depth, 3);
    assert_eq!(layout.bands[0].rect.top(), layout.bands[1].rect.top());
    assert!(layout.bands[0].rect.right() < layout.bands[1].rect.left());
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

fn context(id: &str, depth: usize, path: &str) -> VisualDepthContext {
    VisualDepthContext {
        id: id.to_owned(),
        y: (depth as i32 - 1) * 104,
        depth,
        folder_path: Some(PathBuf::from(path)),
        default_name: path.to_owned(),
        default_description: format!("Contents of {path}"),
        terminal: true,
    }
}
