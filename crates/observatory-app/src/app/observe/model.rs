use std::{
    collections::{BTreeSet, HashMap, VecDeque},
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    sync::Arc,
};

use eframe::egui::Vec2;
use observatory_analysis::AuditExecutionPlan;
use observatory_domain::{AuditReport, AuditScope, Confidence, FileId, SymbolId};
use observatory_project_state::{
    AuditPreferences, ObserveColors, ObserveViewKind, ProjectSettings,
};

use super::{
    clipboard::ClipboardJob,
    file_manager::TrashRecord,
    layout::CanvasLayout,
};

#[path = "support/popout_state.rs"]
mod popout_state;

pub(crate) use popout_state::ObservePopout;

pub(crate) const EXPANSION_BATCH_SIZE: usize = 128;

#[derive(Debug, Clone)]
pub(crate) struct InspectCache {
    pub snapshot_key: String,
    pub scope: AuditScope,
    pub preferences: AuditPreferences,
    pub report: Arc<AuditReport>,
    pub plan: Arc<AuditExecutionPlan>,
}

#[derive(Debug, Clone)]
pub(crate) struct ObserveGraphCache {
    pub key: u64,
    pub graph: Arc<VisualGraph>,
}

#[derive(Debug, Clone)]
pub(crate) struct ObserveLayoutCache {
    pub key: u64,
    pub layout: Arc<CanvasLayout>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ExpansionJob {
    pending: VecDeque<PathBuf>,
    total: usize,
    completed: usize,
}

impl ExpansionJob {
    #[must_use]
    pub fn new(paths: BTreeSet<PathBuf>) -> Self {
        let mut ordered = paths.into_iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| {
            left.components()
                .count()
                .cmp(&right.components().count())
                .then_with(|| left.cmp(right))
        });
        let pending = ordered.into_iter().collect::<VecDeque<_>>();
        let total = pending.len();
        Self {
            pending,
            total,
            completed: 0,
        }
    }

    #[must_use]
    pub const fn progress(&self) -> (usize, usize) {
        (self.completed, self.total)
    }

    fn advance(&mut self, expanded: &mut BTreeSet<PathBuf>, maximum: usize) -> bool {
        for _ in 0..maximum {
            let Some(path) = self.pending.pop_front() else {
                break;
            };
            expanded.insert(path);
            self.completed = self.completed.saturating_add(1);
        }
        self.pending.is_empty()
    }
}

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
    pub revision: u64,
    pub nodes: Vec<VisualNode>,
    pub edges: Vec<VisualEdge>,
    pub depth_contexts: Vec<VisualDepthContext>,
}

impl VisualGraph {
    #[must_use]
    pub fn selected_subgraph(&self, selected_node_ids: &BTreeSet<String>) -> Self {
        self.filtered(|node| selected_node_ids.contains(&node.id))
    }

    #[must_use]
    pub fn selected_topology_subgraph(
        &self,
        selected_node_ids: &BTreeSet<String>,
    ) -> Self {
        let directory_roots = self
            .nodes
            .iter()
            .filter(|node| {
                selected_node_ids.contains(&node.id)
                    && matches!(node.kind, VisualNodeKind::Project | VisualNodeKind::Directory)
            })
            .filter_map(|node| node.path.clone())
            .collect::<Vec<_>>();
        self.filtered(|node| {
            selected_node_ids.contains(&node.id)
                || node.path.as_deref().is_some_and(|path| {
                    directory_roots
                        .iter()
                        .any(|root| path != root.as_path() && path.starts_with(root))
                })
        })
    }

    #[must_use]
    pub fn selected_directory_paths(
        &self,
        selected_node_ids: &BTreeSet<String>,
    ) -> BTreeSet<PathBuf> {
        self.nodes
            .iter()
            .filter(|node| {
                selected_node_ids.contains(&node.id)
                    && matches!(node.kind, VisualNodeKind::Project | VisualNodeKind::Directory)
            })
            .filter_map(|node| node.path.clone())
            .collect()
    }

    fn filtered(&self, keep: impl Fn(&VisualNode) -> bool) -> Self {
        let mut graph = self.clone();
        graph.nodes.retain(keep);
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
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.revision.hash(&mut hasher);
        for node in &graph.nodes {
            node.id.hash(&mut hasher);
        }
        graph.revision = hasher.finish();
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
    pub pending_inspect: Option<AuditScope>,
    pub inspect_metric_search: String,
    pub inspect_cache: Option<InspectCache>,
    pub graph_cache: Option<ObserveGraphCache>,
    pub layout_cache: Option<ObserveLayoutCache>,
    pub expansion_job: Option<ExpansionJob>,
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
            pending_inspect: None,
            inspect_metric_search: String::new(),
            inspect_cache: None,
            graph_cache: None,
            layout_cache: None,
            expansion_job: None,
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
        self.inspect_cache = None;
        self.graph_cache = None;
        self.layout_cache = None;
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
        self.layout_cache = None;
        self.reset_camera();
    }

    pub fn set_topology_focus(&mut self, path: PathBuf) {
        self.focus_path = path;
        self.expanded_directories.clear();
        self.expansion_job = None;
        self.branch_offsets.clear();
        self.multi_selected_node_ids.clear();
        self.selection = Some(ObserveSelection::Directory(self.focus_path.clone()));
        self.reset_camera();
    }

    pub fn toggle_directory(&mut self, path: &Path) {
        self.expansion_job = None;
        if self.expanded_directories.contains(path) {
            self.collapse_directory(path);
            return;
        }
        self.expanded_directories.insert(path.to_path_buf());
        self.fit_requested = false;
        self.pending_center_branch = Some(path.to_path_buf());
    }

    pub fn collapse_directory(&mut self, path: &Path) {
        self.expansion_job = None;
        self.expanded_directories
            .retain(|expanded| expanded.as_path() != path && !expanded.starts_with(path));
        self.pending_center_branch = None;
        self.layout_cache = None;
        self.fit_requested = false;
    }

    pub fn start_expand_all(&mut self, mut paths: BTreeSet<PathBuf>) {
        paths.retain(|path| !self.expanded_directories.contains(path));
        self.expansion_job = (!paths.is_empty()).then(|| ExpansionJob::new(paths));
        self.fit_requested = false;
        self.pending_center_branch = None;
    }

    pub fn cancel_expand_all(&mut self) {
        self.expansion_job = None;
    }

    #[must_use]
    pub fn expansion_progress(&self) -> Option<(usize, usize)> {
        self.expansion_job.as_ref().map(ExpansionJob::progress)
    }

    pub fn advance_expansion(&mut self, maximum: usize) -> bool {
        let Some(job) = self.expansion_job.as_mut() else {
            return false;
        };
        let finished = job.advance(&mut self.expanded_directories, maximum);
        self.layout_cache = None;
        if finished {
            self.expansion_job = None;
        }
        !finished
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
        self.expansion_job = None;
        self.branch_offsets.clear();
        self.reset_camera();
    }
}

#[cfg(test)]
#[path = "support/model_tests.rs"]
mod tests;
