mod chrome;
mod diff;
mod editor;
mod guardrails;
mod impact;
mod observe;
mod overview;
mod project;
mod project_picker;
mod review;

use std::{path::PathBuf, sync::Arc, time::Duration};

use eframe::egui;
use observatory_config::ObservatoryConfig;
use observatory_domain::{FileId, ProjectSnapshot, SymbolId};
use observatory_engine::EngineHandle;
use observatory_guard::{AccessState, ProjectWriteLease};

use self::{observe::ObserveState, project_picker::ProjectPicker};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    Overview,
    Observe,
    Impact,
    Review,
    Diff,
    Guardrails,
    Editor,
}

impl View {
    const ALL: [Self; 7] = [
        Self::Overview,
        Self::Observe,
        Self::Impact,
        Self::Review,
        Self::Diff,
        Self::Guardrails,
        Self::Editor,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Observe => "Observe",
            Self::Impact => "Impact",
            Self::Review => "Review",
            Self::Diff => "Diff",
            Self::Guardrails => "Guardrails",
            Self::Editor => "Editor",
        }
    }

    const fn glyph(self) -> &'static str {
        match self {
            Self::Overview => "◫",
            Self::Observe => "◉",
            Self::Impact => "◎",
            Self::Review => "△",
            Self::Diff => "⇄",
            Self::Guardrails => "◇",
            Self::Editor => "✎",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum EditorTarget {
    ProjectFile { relative_path: PathBuf },
    ObservatoryFile { absolute_path: PathBuf, label: String },
}

#[derive(Default)]
pub(crate) struct EditorState {
    pub target: Option<EditorTarget>,
    pub buffer: String,
    pub expected_hash: String,
    pub dirty: bool,
    pub message: Option<String>,
}

pub struct ObservatoryApp {
    pub(crate) root: Option<PathBuf>,
    pub(crate) engine: Option<EngineHandle>,
    pub(crate) snapshot: Option<Arc<ProjectSnapshot>>,
    pub(crate) config: Option<ObservatoryConfig>,
    pub(crate) access: Option<AccessState>,
    pub(crate) exclusive_lease: Option<ProjectWriteLease>,
    pub(crate) current_view: View,
    pub(crate) navigation_open: bool,
    pub(crate) selected_file: Option<FileId>,
    pub(crate) selected_symbol: Option<SymbolId>,
    pub(crate) observe: ObserveState,
    pub(crate) alert_search: String,
    pub(crate) guardrails_dirty: bool,
    pub(crate) basic_config_hash: Option<String>,
    pub(crate) automatic_review_enabled: bool,
    pub(crate) scanning: bool,
    pub(crate) status: String,
    pub(crate) editor: EditorState,
    prompt_for_project: bool,
    rendered_once: bool,
    project_picker: ProjectPicker,
}

impl ObservatoryApp {
    pub fn new(initial_root: Option<PathBuf>) -> Self {
        let prompt_for_project = initial_root.is_none();
        let mut app = Self {
            root: None,
            engine: None,
            snapshot: None,
            config: None,
            access: None,
            exclusive_lease: None,
            current_view: View::Overview,
            navigation_open: true,
            selected_file: None,
            selected_symbol: None,
            observe: ObserveState::default(),
            alert_search: String::new(),
            guardrails_dirty: false,
            basic_config_hash: None,
            automatic_review_enabled: true,
            scanning: false,
            status: "Choose a project folder to begin".to_owned(),
            editor: EditorState::default(),
            prompt_for_project,
            rendered_once: false,
            project_picker: ProjectPicker::default(),
        };
        if let Some(root) = initial_root {
            app.open_project(root);
            if app.root.is_none() {
                app.prompt_for_project = true;
            }
        }
        app
    }
}

impl eframe::App for ObservatoryApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_project_picker();
        self.poll_observe_clipboard(context);
        self.poll_engine(context);
        self.top_bar(context);
        self.navigation(context);
        self.status_bar(context);
        egui::CentralPanel::default().show(context, |ui| {
            if self.root.is_none() {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.landing(ui));
                return;
            }
            match self.current_view {
                View::Overview => {
                    egui::ScrollArea::vertical()
                        .id_salt("overview-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.overview_view(ui));
                }
                View::Observe => self.observe_view(ui),
                View::Impact => {
                    egui::ScrollArea::vertical()
                        .id_salt("impact-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.impact_view(ui));
                }
                View::Review => {
                    egui::ScrollArea::vertical()
                        .id_salt("review-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.review_view(ui));
                }
                View::Diff => self.diff_view(ui),
                View::Guardrails => {
                    egui::ScrollArea::vertical()
                        .id_salt("guardrails-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.guardrails_view(ui));
                }
                View::Editor => self.editor_view(ui),
            }
        });

        let should_prompt = self.prompt_for_project && self.rendered_once && self.root.is_none();
        self.rendered_once = true;
        if should_prompt {
            self.prompt_for_project = false;
            self.open_project_picker(context);
        }
        context.request_repaint_after(Duration::from_millis(250));
    }
}

#[cfg(test)]
mod tests {
    use super::ObservatoryApp;

    #[test]
    fn no_startup_project_requests_folder_picker() {
        let app = ObservatoryApp::new(None);
        assert!(app.prompt_for_project);
        assert!(!app.rendered_once);
        assert!(app.root.is_none());
    }
}
