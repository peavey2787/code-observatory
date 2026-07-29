use std::{collections::HashMap, path::PathBuf};

use eframe::egui::{Pos2, Rect, Vec2};
use observatory_domain::Confidence;

use super::{
    center_pending_branch, desired_canvas_height, layout, transform_rect, visible_node_indices,
};
use crate::app::observe::{
    layout::{CanvasLayout, DepthBand},
    model::{ObserveState, VisualGraph, VisualNode, VisualNodeKind},
};

#[test]
fn canvas_height_grows_for_deep_graphs_instead_of_clipping_after_four_layers() {
    let graph = VisualGraph {
        revision: 0,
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
    let canvas_layout = layout::build(900.0, &graph, &[], &[], &HashMap::new());
    assert_eq!(canvas_layout.bands.len(), 12);
    assert!(desired_canvas_height(&canvas_layout, 1.0) > 1_000.0);
}

#[test]
fn newest_branch_top_is_centered_in_the_visible_view() {
    let mut state = ObserveState::default();
    state.fit_requested = false;
    state.zoom = 1.0;
    state.pending_center_branch = Some(PathBuf::from("src"));
    let band = DepthBand {
        section_id: Some("topology-children:src".to_owned()),
        depth: 3,
        folder_path: Some(PathBuf::from("src")),
        collapsible_path: Some(PathBuf::from("src")),
        default_name: "src".to_owned(),
        terminal: false,
        rect: Rect::from_min_size(Pos2::new(700.0, 260.0), Vec2::new(312.0, 180.0)),
        header_height: 44.0,
        label_lines: Vec::new(),
        description_lines: Vec::new(),
        color: None,
    };
    let layout = CanvasLayout {
        nodes: HashMap::new(),
        bands: vec![band.clone()],
        bounds: band.rect,
        node_indices_by_vertical: Vec::new(),
        maximum_node_height: 0.0,
        edge_indices_by_node: HashMap::new(),
    };
    let canvas = Rect::from_min_size(Pos2::ZERO, Vec2::new(1_000.0, 1_400.0));
    let visible = Rect::from_min_size(Pos2::new(0.0, 360.0), Vec2::new(1_000.0, 600.0));

    center_pending_branch(canvas, visible, &mut state, &layout);

    let transformed = transform_rect(canvas, &state, band.rect);
    assert_eq!(
        Pos2::new(transformed.center().x, transformed.top()),
        visible.center()
    );
    assert!(state.pending_center_branch.is_none());
}


#[test]
fn rendering_culls_nodes_outside_the_visible_logical_region() {
    let graph = VisualGraph {
        revision: 0,
        nodes: vec![
            VisualNode {
                id: "near".to_owned(),
                label: "near".to_owned(),
                detail: "folder".to_owned(),
                x: 0.0,
                y: 0.0,
                kind: VisualNodeKind::Directory,
                confidence: Confidence::Exact,
                path: Some(PathBuf::from("near")),
                file_id: None,
                symbol_id: None,
                section_id: None,
                expandable: false,
            },
            VisualNode {
                id: "far".to_owned(),
                label: "far".to_owned(),
                detail: "folder".to_owned(),
                x: 0.0,
                y: 1_000.0,
                kind: VisualNodeKind::Directory,
                confidence: Confidence::Exact,
                path: Some(PathBuf::from("far")),
                file_id: None,
                symbol_id: None,
                section_id: None,
                expandable: false,
            },
        ],
        edges: Vec::new(),
        depth_contexts: Vec::new(),
    };
    let canvas_layout = layout::build(900.0, &graph, &[], &[], &HashMap::new());
    let near = canvas_layout.nodes["near"].rect.expand(1.0);

    let visible = visible_node_indices(&graph, &canvas_layout, near);

    assert_eq!(visible, vec![0]);
}
