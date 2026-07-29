use std::path::{Path, PathBuf};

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
            revision: 0,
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
            revision: 0,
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
            revision: 0,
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
            revision: 0,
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
    fn explicit_hidden_node_overrides_force_visible_path() {
        let graph = VisualGraph {
            revision: 0,
            nodes: vec![node(
                "main",
                "main.rs",
                VisualNodeKind::File,
                "src/main.rs",
            )],
            edges: Vec::new(),
            depth_contexts: Vec::new(),
        };
        let hidden = vec![HiddenObserveNode {
            id: "main".to_owned(),
            label: "main.rs".to_owned(),
            path: Some(PathBuf::from("src/main.rs")),
            hide_descendants: false,
        }];
        let filtered = apply(
            graph,
            &ObserveVisibility::default(),
            &[],
            ObserveQuickFilter::All,
            &hidden,
            Some(Path::new("src/main.rs")),
        );
        assert!(filtered.nodes.is_empty());
    }

    #[test]
    fn sectioned_topology_drops_only_the_hidden_parent_section() {
        let mut left = node("left", "left.rs", VisualNodeKind::File, "a/left.rs");
        left.section_id = Some("topology-children:a".to_owned());
        left.y = 2.0;
        let mut right = node("right", "right.rs", VisualNodeKind::File, "b/right.rs");
        right.section_id = Some("topology-children:b".to_owned());
        right.y = 2.0;
        let graph = VisualGraph {
            revision: 0,
            nodes: vec![left, right],
            edges: Vec::new(),
            depth_contexts: vec![
                crate::app::observe::model::VisualDepthContext {
                    id: "topology-children:a".to_owned(),
                    y: 2,
                    depth: 3,
                    folder_path: Some(PathBuf::from("a")),
                    anchor_node_id: Some("path:a".to_owned()),
                    default_name: "a".to_owned(),
                    default_description: String::new(),
                    terminal: true,
                },
                crate::app::observe::model::VisualDepthContext {
                    id: "topology-children:b".to_owned(),
                    y: 2,
                    depth: 3,
                    folder_path: Some(PathBuf::from("b")),
                    anchor_node_id: Some("path:b".to_owned()),
                    default_name: "b".to_owned(),
                    default_description: String::new(),
                    terminal: true,
                },
            ],
        };
        let hidden = vec![HiddenObserveNode {
            id: "left".to_owned(),
            label: "left.rs".to_owned(),
            path: Some(PathBuf::from("a/left.rs")),
            hide_descendants: false,
        }];
        let filtered = apply(
            graph,
            &ObserveVisibility::default(),
            &[],
            ObserveQuickFilter::All,
            &hidden,
            None,
        );
        assert_eq!(filtered.depth_contexts.len(), 1);
        assert_eq!(filtered.depth_contexts[0].id, "topology-children:b");
    }

    #[test]
    fn hidden_folder_removes_its_complete_subtree_until_restored() {
        let graph = VisualGraph {
            revision: 0,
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
            section_id: None,
            expandable: false,
        }
    }
