use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
};

use eframe::egui::Vec2;
use observatory_domain::{Confidence, FileId, SymbolId};
use observatory_project_state::{ObserveColors, ObserveViewKind, ProjectSettings};

use super::{clipboard::ClipboardJob, file_manager::TrashRecord};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VisualNodeKind {
    Project,
    Directory,
    File,
    Container,
    Symbol,
    Unresolved,
}

#[derive(Debug, Clone)]
pub(crate) struct VisualNode {
    pub id: String,
    pub label: String,
    pub detail: String,
    pub x: f32,
    pub y: f32,
    pub kind: VisualNodeKind,
    pub confidence: Confidence,
    pub path: Option<PathBuf>,
    pub file_id: Option<FileId>,
    pub symbol_id: Option<SymbolId>,
    pub section_id: Option<String>,
    pub expandable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VisualDepthContext {
    pub id: String,
    pub y: i32,
    pub depth: usize,
    pub folder_path: Option<PathBuf>,
    pub anchor_node_id: Option<String>,
    pub default_name: String,
    pub default_description: String,
    pub terminal: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct VisualEdge {
    pub id: Option<String>,
    pub from: String,
    pub to: String,
    pub label: String,
    pub confidence: Confidence,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct VisualGraph {
    pub nodes: Vec<VisualNode>,
    pub edges: Vec<VisualEdge>,
    pub depth_contexts: Vec<VisualDepthContext>,
}

impl VisualGraph {
    #[must_use]
    pub fn selected_subgraph(&self, selected_node_ids: &BTreeSet<String>) -> Self {
        let mut graph = self.clone();
        graph
            .nodes
            .retain(|node| selected_node_ids.contains(&node.id));
        for node in &mut graph.nodes {
            node.expandable = false;
        }
        let retained_ids = graph
            .nodes
            .iter()
            .map(|node| node.id.clone())
            .collect::<BTreeSet<_>>();
        graph.edges.retain(|edge| {
            retained_ids.contains(&edge.from) && retained_ids.contains(&edge.to)
        });
        let retained_sections = graph
            .nodes
            .iter()
            .filter_map(|node| node.section_id.clone())
            .collect::<BTreeSet<_>>();
        graph
            .depth_contexts
            .retain(|context| retained_sections.contains(&context.id));
        graph
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ObserveSelection {
    Directory(PathBuf),
    File(FileId),
    PathFile(PathBuf),
    Symbol(SymbolId),
    Reference(String),
    UnresolvedReference(String),
    Depth {
        depth: usize,
        folder_path: Option<PathBuf>,
        default_name: String,
    },
}

pub(crate) struct ObserveState {
    pub settings: ProjectSettings,
    pub focus_path: PathBuf,
    pub expanded_directories: BTreeSet<PathBuf>,
    pub force_visible_path: Option<PathBuf>,
    pub search: String,
    pub pan: Vec2,
    pub zoom: f32,
    pub fit_requested: bool,
    pub branch_offsets: HashMap<String, Vec2>,
    pub pending_center_branch: Option<PathBuf>,
    pub selection: Option<ObserveSelection>,
    pub multi_selected_node_ids: BTreeSet<String>,
    pub correction_search: String,
    pub correction_confidence: Confidence,
    pub message: Option<String>,
    pub palette_editor_open: bool,
    pub hidden_items_open: bool,
    pub palette_draft: ObserveColors,
    pub pending_open_file: Option<PathBuf>,
    pub settings_dirty: bool,
    pub action_message: Option<String>,
    pub action_name: String,
    pub cut_path: Option<PathBuf>,
    pub pending_trash: Option<PathBuf>,
    pub last_trashed: Option<TrashRecord>,
    pub clipboard_job: ClipboardJob,
}

impl Default for ObserveState {
    fn default() -> Self {
        Self::from_settings(ProjectSettings::default())
    }
}

impl ObserveState {
    #[must_use]
    pub fn from_settings(settings: ProjectSettings) -> Self {
        let palette_draft = settings.observe.colors.clone();
        Self {
            settings,
            focus_path: PathBuf::new(),
            expanded_directories: BTreeSet::new(),
            force_visible_path: None,
            search: String::new(),
            pan: Vec2::new(28.0, 36.0),
            zoom: 1.0,
            fit_requested: true,
            branch_offsets: HashMap::new(),
            pending_center_branch: None,
            selection: None,
            multi_selected_node_ids: BTreeSet::new(),
            correction_search: String::new(),
            correction_confidence: Confidence::High,
            message: None,
            palette_editor_open: false,
            hidden_items_open: false,
            palette_draft,
            pending_open_file: None,
            settings_dirty: false,
            action_message: None,
            action_name: String::new(),
            cut_path: None,
            pending_trash: None,
            last_trashed: None,
            clipboard_job: ClipboardJob::default(),
        }
    }

    pub fn apply_settings(&mut self, settings: ProjectSettings) {
        self.palette_draft = settings.observe.colors.clone();
        self.settings = settings;
    }

    pub fn open_palette_editor(&mut self) {
        self.palette_draft = self.settings.observe.colors.clone();
        self.palette_editor_open = true;
    }

    pub fn reset_camera(&mut self) {
        self.pending_center_branch = None;
        self.fit_requested = true;
    }

    pub fn realign_tree(&mut self) {
        self.branch_offsets.clear();
        self.reset_camera();
    }

    pub fn set_topology_focus(&mut self, path: PathBuf) {
        self.focus_path = path;
        self.expanded_directories.clear();
        self.branch_offsets.clear();
        self.multi_selected_node_ids.clear();
        self.selection = Some(ObserveSelection::Directory(self.focus_path.clone()));
        self.reset_camera();
    }

    pub fn toggle_directory(&mut self, path: &Path) {
        if self.expanded_directories.contains(path) {
            self.collapse_directory(path);
            return;
        }
        self.expanded_directories.insert(path.to_path_buf());
        self.fit_requested = false;
        self.pending_center_branch = Some(path.to_path_buf());
    }

    pub fn collapse_directory(&mut self, path: &Path) {
        self.expanded_directories
            .retain(|expanded| expanded.as_path() != path && !expanded.starts_with(path));
        self.pending_center_branch = None;
        self.fit_requested = false;
    }

    pub fn toggle_multi_selection(&mut self, node_id: &str) {
        if !self.multi_selected_node_ids.remove(node_id) {
            self.multi_selected_node_ids.insert(node_id.to_owned());
        }
    }

    pub fn clear_multi_selection(&mut self) {
        self.multi_selected_node_ids.clear();
    }

    pub fn set_view(&mut self, view: ObserveViewKind) {
        self.settings.observe.view = view;
        self.selection = None;
        self.multi_selected_node_ids.clear();
        self.branch_offsets.clear();
        self.reset_camera();
    }
}

pub(crate) struct ObservePopout {
    pub node_ids: BTreeSet<String>,
    pan: Vec2,
    zoom: f32,
    fit_requested: bool,
    branch_offsets: HashMap<String, Vec2>,
    pending_center_branch: Option<PathBuf>,
}

impl ObservePopout {
    #[must_use]
    pub fn new(node_ids: BTreeSet<String>) -> Self {
        Self {
            node_ids,
            pan: Vec2::new(28.0, 36.0),
            zoom: 1.0,
            fit_requested: true,
            branch_offsets: HashMap::new(),
            pending_center_branch: None,
        }
    }

    pub fn swap_camera(&mut self, state: &mut ObserveState) {
        std::mem::swap(&mut self.pan, &mut state.pan);
        std::mem::swap(&mut self.zoom, &mut state.zoom);
        std::mem::swap(&mut self.fit_requested, &mut state.fit_requested);
        std::mem::swap(&mut self.branch_offsets, &mut state.branch_offsets);
        std::mem::swap(
            &mut self.pending_center_branch,
            &mut state.pending_center_branch,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::BTreeSet,
        path::{Path, PathBuf},
    };

    use observatory_domain::Confidence;

    use super::{ObserveState, VisualEdge, VisualGraph, VisualNode, VisualNodeKind};

    #[test]
    fn toggling_a_directory_twice_expands_then_collapses_its_branch() {
        let mut state = ObserveState::default();
        state.toggle_directory(Path::new("src"));
        assert!(state.expanded_directories.contains(Path::new("src")));
        state.toggle_directory(Path::new("src"));
        assert!(!state.expanded_directories.contains(Path::new("src")));
    }

    #[test]
    fn newest_expansion_requests_centering_without_refitting_everything() {
        let mut state = ObserveState::default();
        state.fit_requested = false;
        state.toggle_directory(Path::new("src"));
        assert_eq!(state.pending_center_branch.as_deref(), Some(Path::new("src")));
        assert!(!state.fit_requested);
    }

    #[test]
    fn closing_a_branch_removes_only_that_folder_and_its_descendants() {
        let mut state = ObserveState::default();
        state.expanded_directories = [
            PathBuf::new(),
            PathBuf::from("src"),
            PathBuf::from("src/app"),
            PathBuf::from("tests"),
        ]
        .into_iter()
        .collect();

        state.collapse_directory(Path::new("src"));

        assert!(state.expanded_directories.contains(Path::new("")));
        assert!(!state.expanded_directories.contains(Path::new("src")));
        assert!(!state.expanded_directories.contains(Path::new("src/app")));
        assert!(state.expanded_directories.contains(Path::new("tests")));
    }

    #[test]
    fn control_selection_toggles_each_node_independently() {
        let mut state = ObserveState::default();
        state.toggle_multi_selection("a");
        state.toggle_multi_selection("b");
        state.toggle_multi_selection("a");
        assert_eq!(
            state.multi_selected_node_ids,
            ["b".to_owned()].into_iter().collect()
        );
    }

    #[test]
    fn selected_subgraph_keeps_only_selected_nodes_and_internal_edges() {
        let graph = VisualGraph {
            nodes: vec![test_node("a"), test_node("b")],
            edges: vec![VisualEdge {
                id: None,
                from: "a".to_owned(),
                to: "b".to_owned(),
                label: "contains".to_owned(),
                confidence: Confidence::Exact,
            }],
            depth_contexts: Vec::new(),
        };
        let selected = BTreeSet::from(["a".to_owned()]);

        let filtered = graph.selected_subgraph(&selected);

        assert_eq!(filtered.nodes.len(), 1);
        assert_eq!(filtered.nodes[0].id, "a");
        assert!(!filtered.nodes[0].expandable);
        assert!(filtered.edges.is_empty());
    }

    fn test_node(id: &str) -> VisualNode {
        VisualNode {
            id: id.to_owned(),
            label: id.to_owned(),
            detail: String::new(),
            x: 0.0,
            y: 0.0,
            kind: VisualNodeKind::Directory,
            confidence: Confidence::Exact,
            path: Some(PathBuf::from(id)),
            file_id: None,
            symbol_id: None,
            section_id: None,
            expandable: true,
        }
    }
}
