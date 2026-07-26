use std::collections::HashSet;

use eframe::egui::{self, RichText};
use observatory_project_state::{ObserveColors, ObserveVisibility};

use super::{
    model::{VisualGraph, VisualNode},
    palette::{self, NodeCategory},
};
use crate::theme::MUTED;

pub(crate) fn apply(mut graph: VisualGraph, visibility: &ObserveVisibility) -> VisualGraph {
    graph
        .nodes
        .retain(|node| category_visible(palette::node_category(node), visibility));
    let visible_ids = graph
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect::<HashSet<_>>();
    graph.edges.retain(|edge| {
        visible_ids.contains(edge.from.as_str()) && visible_ids.contains(edge.to.as_str())
    });
    graph
}

pub(crate) fn show_category_toggles(
    ui: &mut egui::Ui,
    visibility: &mut ObserveVisibility,
    colors: &ObserveColors,
) -> bool {
    let mut changed = false;
    ui.label(RichText::new("Visible categories").strong());
    ui.add(
        egui::Label::new(
            RichText::new("Hide or restore every color-coded node category.")
                .small()
                .color(MUTED),
        )
        .wrap(),
    );
    ui.add_space(4.0);
    for category in NodeCategory::ALL {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(palette::category_color(category, colors), "■");
            changed |= ui
                .checkbox(visibility_mut(visibility, category), category.label())
                .changed();
        });
    }
    changed
}

fn category_visible(category: NodeCategory, visibility: &ObserveVisibility) -> bool {
    match category {
        NodeCategory::Project => visibility.project,
        NodeCategory::Folder => visibility.folders,
        NodeCategory::Readme => visibility.readme,
        NodeCategory::Git => visibility.git,
        NodeCategory::Rust => visibility.rust,
        NodeCategory::OtherFile => visibility.other_files,
        NodeCategory::Container => visibility.containers,
        NodeCategory::Symbol => visibility.symbols,
        NodeCategory::Unresolved => visibility.unresolved,
    }
}

fn visibility_mut(
    visibility: &mut ObserveVisibility,
    category: NodeCategory,
) -> &mut bool {
    match category {
        NodeCategory::Project => &mut visibility.project,
        NodeCategory::Folder => &mut visibility.folders,
        NodeCategory::Readme => &mut visibility.readme,
        NodeCategory::Git => &mut visibility.git,
        NodeCategory::Rust => &mut visibility.rust,
        NodeCategory::OtherFile => &mut visibility.other_files,
        NodeCategory::Container => &mut visibility.containers,
        NodeCategory::Symbol => &mut visibility.symbols,
        NodeCategory::Unresolved => &mut visibility.unresolved,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use observatory_domain::Confidence;
    use observatory_project_state::ObserveVisibility;

    use super::apply;
    use crate::app::observe::model::{
        VisualEdge, VisualGraph, VisualNode, VisualNodeKind,
    };

    #[test]
    fn hiding_git_removes_git_nodes_and_their_edges() {
        let graph = VisualGraph {
            nodes: vec![
                VisualNode {
                    id: "root".to_owned(),
                    label: "root".to_owned(),
                    detail: String::new(),
                    x: 0.0,
                    y: 0.0,
                    kind: VisualNodeKind::Project,
                    confidence: Confidence::Exact,
                    path: Some(PathBuf::new()),
                    file_id: None,
                    symbol_id: None,
                },
                VisualNode {
                    id: "git".to_owned(),
                    label: ".github".to_owned(),
                    detail: String::new(),
                    x: 0.0,
                    y: 1.0,
                    kind: VisualNodeKind::Directory,
                    confidence: Confidence::Exact,
                    path: Some(PathBuf::from(".github")),
                    file_id: None,
                    symbol_id: None,
                },
            ],
            edges: vec![VisualEdge {
                id: None,
                from: "root".to_owned(),
                to: "git".to_owned(),
                label: "contains".to_owned(),
                confidence: Confidence::Exact,
            }],
        };
        let mut visibility = ObserveVisibility::default();
        visibility.git = false;
        let filtered = apply(graph, &visibility);
        assert_eq!(filtered.nodes.len(), 1);
        assert!(filtered.edges.is_empty());
    }
}
