    use std::path::{Path, PathBuf};

    use observatory_domain::{
        AgentAccessMode, AffectedSurface, CoverageSummary, GitSummary, ProjectEntry,
        ProjectEntryKind, ProjectSnapshot, RepositoryMetrics,
    };

    use super::{build, maximum_depth, progressive_parent_path, visible_component_count};

    #[test]
    fn one_layer_shows_immediate_children() {
        assert_eq!(visible_component_count(4, 1), 1);
        assert_eq!(visible_component_count(4, 2), 2);
        assert_eq!(visible_component_count(4, 5), 4);
    }

    #[test]
    fn progressive_parent_follows_the_selected_branch_without_a_cap() {
        let focus = Path::new("");
        let branch = Path::new("one/two/three/four/five/six/seven");
        assert_eq!(
            progressive_parent_path(focus, branch, 8),
            Some(branch.to_path_buf())
        );
        assert_eq!(progressive_parent_path(focus, branch, 9), None);
    }

    #[test]
    fn physical_tree_reaches_beyond_source_indexing_and_four_layers() {
        let mut current = PathBuf::new();
        let mut project_entries = Vec::new();
        // This finite fixture only needs to exceed the historical 4/5-layer failure.
        // Production traversal has no corresponding maximum-depth constant.
        for depth in 1..=12 {
            current.push(format!("level-{depth}"));
            project_entries.push(ProjectEntry {
                relative_path: current.clone(),
                kind: ProjectEntryKind::Directory,
                size_bytes: 0,
            });
        }
        let mut leaf = current.clone();
        leaf.push("binary.asset");
        project_entries.push(ProjectEntry {
            relative_path: leaf.clone(),
            kind: ProjectEntryKind::File,
            size_bytes: 4_096,
        });
        let snapshot = snapshot(project_entries);

        assert_eq!(maximum_depth(&snapshot, Path::new("")), 13);
        let graph = build(&snapshot, Path::new(""), 1, "", Some((&current, 14)));
        assert!(graph.nodes.iter().any(|node| node.path.as_ref() == Some(&leaf)));
        assert!(graph.nodes.iter().any(|node| {
            node.path.as_deref() == Some(Path::new("level-1/level-2/level-3/level-4/level-5"))
        }));
    }

    #[test]
    fn progressive_depth_names_follow_the_folder_that_owns_each_band() {
        let entries = vec![
            directory("src"),
            directory("src/app"),
            file("src/app/main.rs"),
        ];
        let snapshot = snapshot(entries);
        let graph = build(
            &snapshot,
            Path::new(""),
            1,
            "",
            Some((Path::new("src/app"), 4)),
        );
        assert_eq!(graph.depth_contexts[0].default_name, "Root");
        assert_eq!(graph.depth_contexts[1].default_name, "deep-project");
        assert_eq!(graph.depth_contexts[2].default_name, "src");
        assert_eq!(graph.depth_contexts[3].default_name, "app");
        assert!(graph.depth_contexts[3].terminal);
    }

    #[test]
    fn focused_subfolder_replaces_root_depth_metadata() {
        let entries = vec![directory("src"), file("src/main.rs")];
        let snapshot = snapshot(entries);
        let graph = build(&snapshot, Path::new("src"), 1, "", None);
        assert_eq!(graph.depth_contexts[0].default_name, "src");
        assert_eq!(
            graph.depth_contexts[0].folder_path.as_deref(),
            Some(Path::new("src"))
        );
    }

    fn directory(path: &str) -> ProjectEntry {
        ProjectEntry {
            relative_path: PathBuf::from(path),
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
