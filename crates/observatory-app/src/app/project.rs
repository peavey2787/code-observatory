use std::{path::{Path, PathBuf}, sync::Arc};

use eframe::egui;
use observatory_config::{basic_config_path, load_config};
use observatory_domain::{AgentAccessMode, ProjectSnapshot};
use observatory_engine::{EngineEvent, start_engine};
use observatory_guard::{acquire_write_lease, hash_file, initialize_access, set_access};
use observatory_project_state::load_project_settings;

use super::{
    EditorState, ObservatoryApp,
    observe::ObserveState,
    project_picker::ProjectPickerEvent,
};

impl ObservatoryApp {
    pub(super) fn open_project(&mut self, root: PathBuf) {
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
        let automatic_review_enabled = config.basic.automatic_review;
        let basic_path = match basic_config_path(&root) {
            Ok(path) => path,
            Err(error) => {
                self.status = format!("Could not locate the basic policy: {error}");
                return;
            }
        };
        let basic_config_hash = match hash_file(&basic_path) {
            Ok(hash) => hash,
            Err(error) => {
                self.status = format!("Could not fingerprint the basic policy: {error}");
                return;
            }
        };
        let project_settings = match load_project_settings(&root) {
            Ok(settings) => settings,
            Err(error) => {
                self.status = format!("Could not load project view settings: {error}");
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
        self.observe = ObserveState::from_settings(project_settings);
        self.observe_popout = None;
        self.topology_cache = Default::default();
        self.alert_search.clear();
        self.guardrails_dirty = false;
        self.basic_config_hash = Some(basic_config_hash);
        self.automatic_review_enabled = automatic_review_enabled;
        self.scanning = true;
        self.status = "Building interactive repository map…".to_owned();
    }

    pub(super) fn poll_engine(&mut self, context: &egui::Context) {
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
                    let belongs_to_open_project = self
                        .root
                        .as_ref()
                        .is_some_and(|root| snapshot.root == *root);
                    if !belongs_to_open_project {
                        continue;
                    }
                    self.scanning = false;
                    self.status = format!(
                        "Reviewed {} files in {} ms",
                        snapshot.metrics.file_count, snapshot.scan_duration_ms
                    );
                    self.snapshot = Some(snapshot);
                    if self.selected_file.is_none() {
                        self.selected_file = self
                            .snapshot
                            .as_ref()
                            .and_then(|snapshot| snapshot.files.first())
                            .map(|file| file.id.clone());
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

    pub(super) fn open_project_picker(&mut self, context: &egui::Context) {
        if self.project_picker.is_open() {
            self.status = "Project folder browser is already open".to_owned();
            return;
        }
        match self.project_picker.open(context, self.root.clone()) {
            Ok(()) => {
                self.status = "Opening project folder browser…".to_owned();
            }
            Err(error) => {
                self.status = format!("Could not open project folder browser: {error}");
            }
        }
    }

    pub(super) fn poll_project_picker(&mut self) {
        let Some(event) = self.project_picker.poll() else {
            return;
        };
        match event {
            ProjectPickerEvent::Selected(path) => self.open_project(path),
            ProjectPickerEvent::Cancelled if self.root.is_none() => {
                self.status =
                    "No project selected. Use Open project when you are ready.".to_owned();
            }
            ProjectPickerEvent::Cancelled => {}
            ProjectPickerEvent::Failed(error) => {
                self.status = format!(
                    "Project folder browser failed: {error}. You can also launch with a project path."
                );
            }
        }
    }

    pub(crate) fn request_scan(&mut self) {
        if let Some(engine) = &self.engine {
            engine.request_scan();
            self.scanning = true;
            self.status = "Reviewing changes…".to_owned();
        }
    }

    pub(crate) fn absolute_path(&self, relative: &Path) -> Option<PathBuf> {
        self.root.as_ref().map(|root| root.join(relative))
    }

    pub(crate) fn reload_config(&mut self) {
        let Some(root) = self.root.as_ref() else {
            return;
        };
        let basic_path = basic_config_path(root);
        match (
            load_config(root),
            basic_path.and_then(|path| hash_file(&path)),
            load_project_settings(root),
        ) {
            (Ok(config), Ok(hash), Ok(settings)) => {
                self.automatic_review_enabled = config.basic.automatic_review;
                self.config = Some(config);
                self.basic_config_hash = Some(hash);
                self.guardrails_dirty = false;
                self.observe.apply_settings(settings);
                self.status = "Policies and project view settings reloaded".to_owned();
                self.request_scan();
            }
            (config, hash, settings) => {
                let error = config
                    .err()
                    .map(|error| error.to_string())
                    .or_else(|| hash.err().map(|error| error.to_string()))
                    .or_else(|| settings.err().map(|error| error.to_string()))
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
                    self.status = format!(
                        "Cannot change agent access while a writer holds the lease: {error}"
                    );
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

    pub(crate) fn current_snapshot(&self) -> Option<&Arc<ProjectSnapshot>> {
        self.snapshot.as_ref()
    }
}
