use std::{collections::HashSet, path::Path};

use eframe::egui::{self, RichText};
use observatory_project_state::{
    CustomFileCategory, HiddenObserveNode, ObserveColors, ObserveQuickFilter, ObserveVisibility,
};

use super::{
    model::{VisualGraph, VisualNode, VisualNodeKind},
    palette::{self, NodeCategory, NodeCategoryKey},
};
use crate::theme::MUTED;

pub(crate) fn apply(
    mut graph: VisualGraph,
    visibility: &ObserveVisibility,
    custom_categories: &[CustomFileCategory],
    quick_filter: ObserveQuickFilter,
    hidden_nodes: &[HiddenObserveNode],
    force_visible_path: Option<&Path>,
) -> VisualGraph {
    graph.nodes.retain(|node| {
        let forced = force_visible_path.is_some_and(|forced_path| {
            node.path
                .as_deref()
                .is_some_and(|node_path| forced_path.starts_with(node_path))
        });
        let hidden_git_path = !visibility.git
            && node
                .path
                .as_deref()
                .is_some_and(palette::is_git_path);
        forced
            || (!hidden_by_user(node, hidden_nodes)
                && quick_filter_matches(node, quick_filter)
                && !hidden_git_path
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
    let visible_levels = graph
        .nodes
        .iter()
        .map(|node| node.y.round() as i32)
        .collect::<HashSet<_>>();
    graph.edges.retain(|edge| {
        visible_ids.contains(edge.from.as_str()) && visible_ids.contains(edge.to.as_str())
    });
    graph
        .depth_contexts
        .retain(|context| visible_levels.contains(&context.y));
    graph
}

pub(crate) fn show_quick_filters(
    ui: &mut egui::Ui,
    quick_filter: &mut ObserveQuickFilter,
    visibility: &mut ObserveVisibility,
    custom_categories: &mut [CustomFileCategory],
) -> bool {
    let mut changed = false;
    ui.label(RichText::new("Quick views").strong());
    ui.add(
        egui::Label::new(
            RichText::new("Use one button instead of changing every category checkbox.")
                .small()
                .color(MUTED),
        )
        .wrap(),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        changed |= quick_filter_button(
            ui,
            "Only folders",
            ObserveQuickFilter::FoldersOnly,
            quick_filter,
            visibility,
            custom_categories,
        );
        changed |= quick_filter_button(
            ui,
            "Only README files",
            ObserveQuickFilter::ReadmesOnly,
            quick_filter,
            visibility,
            custom_categories,
        );
        changed |= quick_filter_button(
            ui,
            "Only Rust and Cargo",
            ObserveQuickFilter::RustCargoOnly,
            quick_filter,
            visibility,
            custom_categories,
        );
        if ui.button("Reset").clicked() {
            reset_filters(quick_filter, visibility, custom_categories);
            changed = true;
        }
    });
    ui.label(
        RichText::new(format!("Active: {}", quick_filter.label()))
            .small()
            .color(MUTED),
    );
    changed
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

fn quick_filter_button(
    ui: &mut egui::Ui,
    label: &str,
    target: ObserveQuickFilter,
    quick_filter: &mut ObserveQuickFilter,
    visibility: &mut ObserveVisibility,
    custom_categories: &mut [CustomFileCategory],
) -> bool {
    if !ui.selectable_label(*quick_filter == target, label).clicked() {
        return false;
    }
    *quick_filter = target;
    *visibility = ObserveVisibility::default();
    for category in custom_categories {
        category.visible = true;
    }
    true
}

fn reset_filters(
    quick_filter: &mut ObserveQuickFilter,
    visibility: &mut ObserveVisibility,
    custom_categories: &mut [CustomFileCategory],
) {
    *quick_filter = ObserveQuickFilter::All;
    *visibility = ObserveVisibility::default();
    for category in custom_categories {
        category.visible = true;
    }
}

fn quick_filter_matches(node: &VisualNode, quick_filter: ObserveQuickFilter) -> bool {
    match quick_filter {
        ObserveQuickFilter::All => true,
        ObserveQuickFilter::FoldersOnly => {
            matches!(node.kind, VisualNodeKind::Project | VisualNodeKind::Directory)
        }
        ObserveQuickFilter::ReadmesOnly => palette::is_readme_node(node),
        ObserveQuickFilter::RustCargoOnly => palette::is_rust_node(node),
    }
}

fn hidden_by_user(node: &VisualNode, hidden_nodes: &[HiddenObserveNode]) -> bool {
    hidden_nodes.iter().any(|hidden| {
        hidden.id == node.id
            || hidden.path.as_deref().is_some_and(|hidden_path| {
                node.path.as_deref().is_some_and(|node_path| {
                    node_path == hidden_path
                        || (hidden.hide_descendants && node_path.starts_with(hidden_path))
                })
            })
    })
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
    use observatory_project_state::{
        CustomFileCategory, HiddenObserveNode, ObserveQuickFilter, ObserveVisibility,
    };

    use super::apply;
    use crate::app::observe::model::{
        VisualEdge, VisualGraph, VisualNode, VisualNodeKind,
    };

    #[test]
    fn hiding_git_removes_git_nodes_and_their_edges() {
        let graph = VisualGraph {
            nodes: vec![
                node("root", "root", VisualNodeKind::Project, ""),
                node("git", ".github", VisualNodeKind::Directory, ".github"),
            ],
            edges: vec![VisualEdge {
                id: None,
                from: "root".to_owned(),
                to: "git".to_owned(),
                label: "contains".to_owned(),
                confidence: Confidence::Exact,
            }],
            depth_contexts: Vec::new(),
        };
        let mut visibility = ObserveVisibility::default();
        visibility.git = false;
        let filtered = apply(
            graph,
            &visibility,
            &[],
            ObserveQuickFilter::All,
            &[],
            None,
        );
        assert_eq!(filtered.nodes.len(), 1);
        assert!(filtered.edges.is_empty());
    }

    #[test]
    fn hiding_git_removes_readmes_inside_github_metadata() {
        let graph = VisualGraph {
            nodes: vec![node(
                "github-readme",
                "README.md",
                VisualNodeKind::File,
                ".github/README.md",
            )],
            edges: Vec::new(),
            depth_contexts: Vec::new(),
        };
        let visibility = ObserveVisibility {
            git: false,
            ..ObserveVisibility::default()
        };
        let filtered = apply(
            graph,
            &visibility,
            &[],
            ObserveQuickFilter::All,
            &[],
            None,
        );
        assert!(filtered.nodes.is_empty());
    }

    #[test]
    fn hidden_custom_group_removes_matching_files() {
        let graph = VisualGraph {
            nodes: vec![node("config", "app.yaml", VisualNodeKind::File, "app.yaml")],
            edges: Vec::new(),
            depth_contexts: Vec::new(),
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
            ObserveQuickFilter::All,
            &[],
            None,
        );
        assert!(filtered.nodes.is_empty());
    }

    #[test]
    fn quick_views_select_exact_requested_node_types() {
        let graph = VisualGraph {
            nodes: vec![
                node("root", "root", VisualNodeKind::Project, ""),
                node("folder", "src", VisualNodeKind::Directory, "src"),
                node("readme", "README.md", VisualNodeKind::File, "README.md"),
                node("rust", "Cargo.toml", VisualNodeKind::File, "Cargo.toml"),
                node("other", "logo.png", VisualNodeKind::File, "logo.png"),
            ],
            edges: Vec::new(),
            depth_contexts: Vec::new(),
        };
        let folders = apply(
            graph.clone(),
            &ObserveVisibility::default(),
            &[],
            ObserveQuickFilter::FoldersOnly,
            &[],
            None,
        );
        assert_eq!(folders.nodes.len(), 2);
        let readmes = apply(
            graph.clone(),
            &ObserveVisibility::default(),
            &[],
            ObserveQuickFilter::ReadmesOnly,
            &[],
            None,
        );
        assert_eq!(readmes.nodes[0].label, "README.md");
        let rust = apply(
            graph,
            &ObserveVisibility::default(),
            &[],
            ObserveQuickFilter::RustCargoOnly,
            &[],
            None,
        );
        assert_eq!(rust.nodes[0].label, "Cargo.toml");
    }

    #[test]
    fn hidden_folder_removes_its_complete_subtree_until_restored() {
        let graph = VisualGraph {
            nodes: vec![
                node("src", "src", VisualNodeKind::Directory, "src"),
                node("nested", "main.rs", VisualNodeKind::File, "src/main.rs"),
                node("docs", "docs", VisualNodeKind::Directory, "docs"),
            ],
            edges: Vec::new(),
            depth_contexts: Vec::new(),
        };
        let hidden = vec![HiddenObserveNode {
            id: "src".to_owned(),
            label: "src".to_owned(),
            path: Some(PathBuf::from("src")),
            hide_descendants: true,
        }];
        let filtered = apply(
            graph,
            &ObserveVisibility::default(),
            &[],
            ObserveQuickFilter::All,
            &hidden,
            None,
        );
        assert_eq!(filtered.nodes.len(), 1);
        assert_eq!(filtered.nodes[0].label, "docs");
    }

    fn node(id: &str, label: &str, kind: VisualNodeKind, path: &str) -> VisualNode {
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
        }
    }
}
