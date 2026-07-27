use std::{collections::HashSet, path::Path};

use eframe::egui::{self, RichText};
use observatory_project_state::{CustomFileCategory, ObserveColors, ObserveVisibility};

use super::{
    model::VisualGraph,
    palette::{self, NodeCategory, NodeCategoryKey},
};
use crate::theme::MUTED;

pub(crate) fn apply(
    mut graph: VisualGraph,
    visibility: &ObserveVisibility,
    custom_categories: &[CustomFileCategory],
    force_visible_path: Option<&Path>,
) -> VisualGraph {
    graph.nodes.retain(|node| {
        let forced = force_visible_path.is_some_and(|forced_path| {
            node.path.as_deref().is_some_and(|node_path| {
                forced_path.starts_with(node_path)
            })
        });
        let hidden_git_path = !visibility.git
            && node
                .path
                .as_deref()
                .is_some_and(palette::is_git_path);
        forced
            || (!hidden_git_path
                && category_visible(
                    palette::node_category(node, custom_categories),
                    visibility,
                    custom_categories,
                ))
    });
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
    custom_categories: &mut [CustomFileCategory],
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
    for category in custom_categories {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(palette::rgb_color(category.color), "■");
            let label = if category.name.trim().is_empty() {
                "Unnamed custom group"
            } else {
                category.name.as_str()
            };
            changed |= ui.checkbox(&mut category.visible, label).changed();
        });
    }
    changed
}

fn category_visible(
    category: NodeCategoryKey,
    visibility: &ObserveVisibility,
    custom_categories: &[CustomFileCategory],
) -> bool {
    match category {
        NodeCategoryKey::BuiltIn(NodeCategory::Project) => visibility.project,
        NodeCategoryKey::BuiltIn(NodeCategory::Folder) => visibility.folders,
        NodeCategoryKey::BuiltIn(NodeCategory::Readme) => visibility.readme,
        NodeCategoryKey::BuiltIn(NodeCategory::Git) => visibility.git,
        NodeCategoryKey::BuiltIn(NodeCategory::Rust) => visibility.rust,
        NodeCategoryKey::BuiltIn(NodeCategory::OtherFile) => visibility.other_files,
        NodeCategoryKey::BuiltIn(NodeCategory::Container) => visibility.containers,
        NodeCategoryKey::BuiltIn(NodeCategory::Symbol) => visibility.symbols,
        NodeCategoryKey::BuiltIn(NodeCategory::Unresolved) => visibility.unresolved,
        NodeCategoryKey::Custom(index) => custom_categories
            .get(index)
            .is_none_or(|category| category.visible),
    }
}

fn visibility_mut(visibility: &mut ObserveVisibility, category: NodeCategory) -> &mut bool {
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
    use observatory_project_state::{CustomFileCategory, ObserveVisibility};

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
        let filtered = apply(graph, &visibility, &[], None);
        assert_eq!(filtered.nodes.len(), 1);
        assert!(filtered.edges.is_empty());
    }

    #[test]
    fn hiding_git_removes_readmes_inside_github_metadata() {
        let graph = VisualGraph {
            nodes: vec![VisualNode {
                id: "github-readme".to_owned(),
                label: "README.md".to_owned(),
                detail: String::new(),
                x: 0.0,
                y: 1.0,
                kind: VisualNodeKind::File,
                confidence: Confidence::Exact,
                path: Some(PathBuf::from(".github/README.md")),
                file_id: None,
                symbol_id: None,
            }],
            edges: Vec::new(),
        };
        let visibility = ObserveVisibility {
            git: false,
            ..ObserveVisibility::default()
        };
        let filtered = apply(graph, &visibility, &[], None);
        assert!(filtered.nodes.is_empty());
    }

    #[test]
    fn hidden_custom_group_removes_matching_files() {
        let graph = VisualGraph {
            nodes: vec![VisualNode {
                id: "config".to_owned(),
                label: "app.yaml".to_owned(),
                detail: String::new(),
                x: 0.0,
                y: 1.0,
                kind: VisualNodeKind::File,
                confidence: Confidence::Exact,
                path: Some(PathBuf::from("app.yaml")),
                file_id: None,
                symbol_id: None,
            }],
            edges: Vec::new(),
        };
        let categories = vec![CustomFileCategory {
            extensions: ".yaml".to_owned(),
            visible: false,
            ..CustomFileCategory::default()
        }];
        let filtered = apply(
            graph,
            &ObserveVisibility::default(),
            &categories,
            None,
        );
        assert!(filtered.nodes.is_empty());
    }
}
