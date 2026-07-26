mod diff;
mod editor;
mod explorer;
mod guardrails;
mod impact;
mod overview;
mod review;

use std::{path::{Path, PathBuf}, sync::Arc, time::Duration};

use eframe::egui::{self, Align, Layout, RichText};
use observatory_config::{ObservatoryConfig, load_config};
use observatory_domain::{AgentAccessMode, FileId, ProjectSnapshot, SymbolId};
use observatory_engine::{EngineEvent, EngineHandle, start_engine};
use observatory_guard::{
    AccessState, ProjectWriteLease, acquire_write_lease, hash_file, initialize_access, set_access,
};

use crate::theme::{ACCENT, DANGER, GOOD, MUTED, PANEL};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    Overview,
    Explorer,
    Impact,
    Review,
    Diff,
    Guardrails,
    Editor,
}

impl View {
    const ALL: [Self; 7] = [
        Self::Overview,
        Self::Explorer,
        Self::Impact,
        Self::Review,
        Self::Diff,
        Self::Guardrails,
        Self::Editor,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Explorer => "Code map",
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
            Self::Explorer => "⌘",
            Self::Impact => "◎",
            Self::Review => "△",
            Self::Diff => "⇄",
            Self::Guardrails => "◇",
            Self::Editor => "✎",
        }
    }
}

#[derive(Default)]
pub(crate) struct EditorState {
    pub relative_path: Option<PathBuf>,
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
    pub(crate) selected_file: Option<FileId>,
    pub(crate) selected_symbol: Option<SymbolId>,
    pub(crate) explorer_search: String,
    pub(crate) alert_search: String,
    pub(crate) guardrails_dirty: bool,
    pub(crate) basic_config_hash: Option<String>,
    pub(crate) scanning: bool,
    pub(crate) status: String,
    pub(crate) editor: EditorState,
    prompt_for_project: bool,
    rendered_once: bool,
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
            selected_file: None,
            selected_symbol: None,
            explorer_search: String::new(),
            alert_search: String::new(),
            guardrails_dirty: false,
            basic_config_hash: None,
            scanning: false,
            status: "Choose a project folder to begin".to_owned(),
            editor: EditorState::default(),
            prompt_for_project,
            rendered_once: false,
        };
        if let Some(root) = initial_root {
            app.open_project(root);
            if app.root.is_none() {
                app.prompt_for_project = true;
            }
        }
        app
    }

    fn open_project(&mut self, root: PathBuf) {
        if !root.is_dir() {
            self.status = format!("Project path is not a directory: {}", root.display());
            return;
        }
        let root = match root.canonicalize() {
            Ok(root) => root,
            Err(error) => {
                self.status = format!("Could not open project path {}: {error}", root.display());
                return;
            }
        };
        if self.root.as_ref() == Some(&root) {
            self.status = "Project is already open; reviewing it again…".to_owned();
            self.request_scan();
            return;
        }
        let config = match load_config(&root) {
            Ok(config) => config,
            Err(error) => {
                self.status = format!("Could not load project policy: {error}");
                return;
            }
        };
        let basic_config_hash = match hash_file(&root.join(".observatory/config.toml")) {
            Ok(hash) => hash,
            Err(error) => {
                self.status = format!("Could not fingerprint the basic policy: {error}");
                return;
            }
        };
        let access = match initialize_access(&root, config.basic.agent_access.default_mode) {
            Ok(access) => access,
            Err(error) => {
                self.status = format!("Could not initialize agent access: {error}");
                return;
            }
        };
        let exclusive_lease = if access.mode == AgentAccessMode::Locked {
            match acquire_write_lease(&root) {
                Ok(lease) => Some(lease),
                Err(error) => {
                    self.status = format!("Could not restore locked mode: {error}");
                    return;
                }
            }
        } else {
            None
        };
        let engine = match start_engine(root.clone()) {
            Ok(engine) => engine,
            Err(error) => {
                self.status = format!("Could not start background review: {error}");
                return;
            }
        };

        self.exclusive_lease = exclusive_lease;
        self.root = Some(root);
        self.config = Some(config);
        self.access = Some(access);
        self.engine = Some(engine);
        self.snapshot = None;
        self.selected_file = None;
        self.selected_symbol = None;
        self.editor = EditorState::default();
        self.guardrails_dirty = false;
        self.basic_config_hash = Some(basic_config_hash);
        self.scanning = true;
        self.status = "Building code map…".to_owned();
    }

    fn poll_engine(&mut self, context: &egui::Context) {
        let Some(engine) = &self.engine else {
            return;
        };
        while let Ok(event) = engine.events().try_recv() {
            match event {
                EngineEvent::Scanning => {
                    self.scanning = true;
                    self.status = "Reviewing changes…".to_owned();
                }
                EngineEvent::Snapshot(snapshot) => {
                    self.scanning = false;
                    self.status = format!(
                        "Reviewed {} files in {} ms",
                        snapshot.metrics.file_count, snapshot.scan_duration_ms
                    );
                    self.snapshot = Some(snapshot);
                    if self.selected_file.is_none() {
                        self.selected_file = self.snapshot.as_ref().and_then(|snapshot| snapshot.files.first()).map(|file| file.id.clone());
                    }
                }
                EngineEvent::Error(error) => {
                    self.scanning = false;
                    self.status = error;
                }
            }
            context.request_repaint();
        }
    }

    fn choose_project(&mut self) {
        let mut dialog = rfd::FileDialog::new().set_title("Choose a project folder");
        if let Some(root) = &self.root {
            dialog = dialog.set_directory(root);
        }
        match dialog.pick_folder() {
            Some(path) => self.open_project(path),
            None if self.root.is_none() => {
                self.status = "No project selected. Use Open project when you are ready.".to_owned();
            }
            None => {}
        }
    }

    pub(crate) fn request_scan(&mut self) {
        if let Some(engine) = &self.engine {
            engine.request_scan();
        }
    }

    pub(crate) fn absolute_path(&self, relative: &Path) -> Option<PathBuf> {
        self.root.as_ref().map(|root| root.join(relative))
    }

    pub(crate) fn reload_config(&mut self) {
        let Some(root) = self.root.as_ref() else {
            return;
        };
        match (load_config(root), hash_file(&root.join(".observatory/config.toml"))) {
            (Ok(config), Ok(hash)) => {
                self.config = Some(config);
                self.basic_config_hash = Some(hash);
                self.guardrails_dirty = false;
                self.status = "Policies reloaded from disk".to_owned();
                self.request_scan();
            }
            (config, hash) => {
                let error = config
                    .err()
                    .map(|error| error.to_string())
                    .or_else(|| hash.err().map(|error| error.to_string()))
                    .unwrap_or_else(|| "unknown policy reload error".to_owned());
                self.status = format!("Could not reload policies: {error}");
            }
        }
    }

    pub(crate) fn set_agent_mode(&mut self, mode: AgentAccessMode) {
        if self.access.as_ref().is_some_and(|state| state.mode == mode) {
            return;
        }
        let Some(root) = self.root.clone() else {
            return;
        };
        let pending_lease = if self.exclusive_lease.is_none() {
            match acquire_write_lease(&root) {
                Ok(lease) => Some(lease),
                Err(error) => {
                    self.status = format!("Cannot change agent access while a writer holds the lease: {error}");
                    return;
                }
            }
        } else {
            None
        };
        let note = match mode {
            AgentAccessMode::ObserveOnly => "Agents may inspect but must not write.",
            AgentAccessMode::Cooperative => {
                "Wrapped write sessions share the project lease; integrations should use hash checks."
            }
            AgentAccessMode::Locked => {
                "Agent wrappers are denied and the observatory holds the project write lease."
            }
        };
        match set_access(&root, mode, note) {
            Ok(state) => {
                if mode == AgentAccessMode::Locked {
                    if self.exclusive_lease.is_none() {
                        self.exclusive_lease = pending_lease;
                    }
                } else {
                    self.exclusive_lease = None;
                }
                self.access = Some(state);
                self.status = format!("Agent access: {}", mode.label());
                self.request_scan();
            }
            Err(error) => self.status = format!("Could not change agent access: {error}"),
        }
    }

    fn top_bar(&mut self, context: &egui::Context) {
        egui::TopBottomPanel::top("top_bar")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(14, 9)))
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("CODE OBSERVATORY").strong().color(ACCENT));
                    ui.separator();
                    if let Some(root) = &self.root {
                        ui.label(RichText::new(root.display().to_string()).monospace().color(MUTED));
                    } else {
                        ui.label(RichText::new("No project open").color(MUTED));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Open project").clicked() {
                            self.choose_project();
                        }
                        if ui.add_enabled(self.engine.is_some() && !self.scanning, egui::Button::new("Review now")).clicked() {
                            self.request_scan();
                        }
                        if self.scanning {
                            ui.spinner();
                        } else {
                            ui.label(RichText::new("● live").color(GOOD));
                        }
                    });
                });
            });
    }

    fn navigation(&mut self, context: &egui::Context) {
        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(184.0)
            .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(10, 12)))
            .show(context, |ui| {
                ui.label(RichText::new("OBSERVE").small().strong().color(MUTED));
                ui.add_space(6.0);
                for view in View::ALL {
                    let selected = self.current_view == view;
                    let label = format!("{}  {}", view.glyph(), view.label());
                    if ui.selectable_label(selected, label).clicked() {
                        self.current_view = view;
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    let access = self.access.as_ref().map_or(AgentAccessMode::ObserveOnly, |state| state.mode);
                    let color = match access {
                        AgentAccessMode::ObserveOnly => ACCENT,
                        AgentAccessMode::Cooperative => GOOD,
                        AgentAccessMode::Locked => DANGER,
                    };
                    ui.label(RichText::new(access.label()).small().strong().color(color));
                    ui.label(RichText::new("Agent gate").small().color(MUTED));
                });
            });
    }

    fn status_bar(&self, context: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(12, 6)))
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).small().color(MUTED));
                    if let Some(snapshot) = &self.snapshot {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} alerts", snapshot.alerts.len())).small().color(MUTED));
                            ui.separator();
                            ui.label(RichText::new(format!("{} symbols", snapshot.metrics.symbol_count)).small().color(MUTED));
                            ui.separator();
                            ui.label(RichText::new(format!("{} LOC", snapshot.metrics.code_lines)).small().color(MUTED));
                        });
                    }
                });
            });
    }

    fn landing(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(110.0);
            ui.label(RichText::new("See the system before changing it.").size(32.0).strong());
            ui.add_space(10.0);
            ui.label(
                RichText::new("Map structure, symbols, dependencies, history, impact, regressions, and guardrails in one place.")
                    .size(16.0)
                    .color(MUTED),
            );
            ui.add_space(24.0);
            if ui.add_sized([170.0, 42.0], egui::Button::new("Open a codebase")).clicked() {
                self.choose_project();
            }
            ui.add_space(12.0);
            ui.label(RichText::new("Project files remain untouched until you explicitly save in the editor.").small().color(MUTED));
        });
    }
}

impl eframe::App for ObservatoryApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_engine(context);
        self.top_bar(context);
        self.navigation(context);
        self.status_bar(context);
        egui::CentralPanel::default().show(context, |ui| {
            if self.root.is_none() {
                self.landing(ui);
                return;
            }
            match self.current_view {
                View::Overview => self.overview_view(ui),
                View::Explorer => self.explorer_view(ui),
                View::Impact => self.impact_view(ui),
                View::Review => self.review_view(ui),
                View::Diff => self.diff_view(ui),
                View::Guardrails => self.guardrails_view(ui),
                View::Editor => self.editor_view(ui),
            }
        });

        let should_prompt = self.prompt_for_project && self.rendered_once && self.root.is_none();
        self.rendered_once = true;
        if should_prompt {
            self.prompt_for_project = false;
            self.choose_project();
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
