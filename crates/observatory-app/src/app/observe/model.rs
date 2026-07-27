use std::path::PathBuf;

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VisualDepthContext {
    pub y: i32,
    pub depth: usize,
    pub folder_path: Option<PathBuf>,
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
    pub progressive_path: PathBuf,
    pub progressive_visible_depth: usize,
    pub force_visible_path: Option<PathBuf>,
    pub search: String,
    pub pan: Vec2,
    pub zoom: f32,
    pub fit_requested: bool,
    pub selection: Option<ObserveSelection>,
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
            progressive_path: PathBuf::new(),
            progressive_visible_depth: 1,
            force_visible_path: None,
            search: String::new(),
            pan: Vec2::new(28.0, 36.0),
            zoom: 1.0,
            fit_requested: true,
            selection: None,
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
        self.fit_requested = true;
    }

    pub fn set_view(&mut self, view: ObserveViewKind) {
        self.settings.observe.view = view;
        self.selection = None;
        self.reset_camera();
    }
}
