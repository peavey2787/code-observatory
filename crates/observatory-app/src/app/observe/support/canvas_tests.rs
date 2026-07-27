use std::path::PathBuf;

use observatory_domain::Confidence;

use super::{desired_canvas_height, layout};
use crate::app::observe::model::{VisualGraph, VisualNode, VisualNodeKind};

#[test]
fn canvas_height_grows_for_deep_graphs_instead_of_clipping_after_four_layers() {
    let graph = VisualGraph {
        nodes: (0..12)
            .map(|depth| VisualNode {
                id: format!("depth-{depth}"),
                label: format!("level-{depth}"),
                detail: "folder".to_owned(),
                x: 0.0,
                y: depth as f32 * 104.0,
                kind: VisualNodeKind::Directory,
                confidence: Confidence::Exact,
                path: Some(PathBuf::from(format!("level-{depth}"))),
                file_id: None,
                symbol_id: None,
                section_id: None,
                expandable: false,
            })
            .collect(),
        edges: Vec::new(),
        depth_contexts: Vec::new(),
    };
    let canvas_layout = layout::build(900.0, &graph, &[], &[]);
    assert_eq!(canvas_layout.bands.len(), 12);
    assert!(desired_canvas_height(&canvas_layout, 1.0) > 1_000.0);
}
