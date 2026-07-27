mod actions;
mod breadcrumbs;
mod canvas;
mod clipboard;
mod dependencies;
mod file_manager;
mod filters;
mod layout;
mod management;
mod model;
mod palette;
mod reference_actions;
mod shell_runner;
mod symbols;
mod topology;

use eframe::egui::{self, RichText};
use observatory_project_state::{ObserveViewKind, save_project_settings};

pub(crate) use model::ObserveState;
use model::{ObserveSelection, VisualGraph};

use super::{ObservatoryApp, View};
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn observe_view(&mut self, ui: &mut egui::Ui) {
        let Some(snapshot) = self.snapshot.clone() else {
            widgets::page_title(
                ui,
                "Observe",
                "Preparing the project architecture and reference model.",
            );
            ui.spinner();
            return;
        };

        widgets::scroll_page(ui, "observe-page-scroll", |ui| {
            widgets::page_title(
                ui,
                "Observe",
                concat!(
                    "Start with the architecture, then drill into symbols and dependency links ",
                    "without losing project context."
                ),
            );
            self.observe_top_sections(ui, &snapshot);
            ui.add_space(10.0);
            self.observe_breadcrumb_section(ui, &snapshot);
            if let Some(message) = &self.observe.message {
                ui.add_space(6.0);
                ui.add(egui::Label::new(RichText::new(message).color(MUTED)).wrap());
            }
            ui.add_space(10.0);
            let graph = self.build_observe_graph(&snapshot);
            self.observe_graph_section(ui, &graph);
        });
        self.finish_observe_interactions(&snapshot);
        self.observe_palette_editor(ui.ctx());
    }

    fn observe_top_sections(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        if ui.available_width() >= 900.0 {
            let gap = 10.0_f32;
            let column_width = ((ui.available_width() - gap) * 0.5).max(1.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(column_width, 360.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.observe_filters_frame(ui, snapshot, true),
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(column_width, 360.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.observe_actions_frame(ui, snapshot, true),
                );
            });
        } else {
            egui::CollapsingHeader::new("Filters and view settings")
                .default_open(false)
                .show(ui, |ui| self.observe_filters_frame(ui, snapshot, false));
            ui.add_space(8.0);
            egui::CollapsingHeader::new("Actions")
                .default_open(true)
                .show(ui, |ui| self.observe_actions_frame(ui, snapshot, false));
        }
    }

    fn observe_filters_frame(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        scroll: bool,
    ) {
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                widgets::section_title(ui, "Filters and view settings");
                if scroll {
                    egui::ScrollArea::vertical()
                        .id_salt("observe-filters-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.observe_settings_content(ui, snapshot));
                } else {
                    self.observe_settings_content(ui, snapshot);
                }
            });
    }

    fn observe_actions_frame(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        scroll: bool,
    ) {
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                if self.observe.settings.observe.show_actions_panel {
                    self.observe_actions_panel(ui, snapshot, scroll);
                } else {
                    widgets::section_title(ui, "Actions");
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Actions are hidden. Enable them in Filters and view settings.",
                            )
                            .color(MUTED),
                        )
                        .wrap(),
                    );
                }
            });
    }

    fn observe_settings_content(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        let mut preferences_changed = false;
        ui.horizontal_wrapped(|ui| {
            for view in [
                ObserveViewKind::Topology,
                ObserveViewKind::Symbols,
                ObserveViewKind::Dependencies,
            ] {
                if ui
                    .selectable_label(self.observe.settings.observe.view == view, view.label())
                    .clicked()
                {
                    self.observe.set_view(view);
                    preferences_changed = true;
                }
            }
        });
        ui.add_space(6.0);
        ui.label("Find");
        ui.add(
            egui::TextEdit::singleline(&mut self.observe.search)
                .hint_text("folder, file, role, or symbol…")
                .desired_width(ui.available_width().max(1.0)),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Depth");
            preferences_changed |= ui
                .add(
                    egui::DragValue::new(&mut self.observe.settings.observe.depth)
                        .range(1..=64)
                        .speed(0.15),
                )
                .changed();
        });
        if self.observe.settings.observe.view == ObserveViewKind::Topology {
            ui.add_space(6.0);
            ui.label(RichText::new("Topology view mode").strong());
            let progressive_changed = ui
                .checkbox(
                    &mut self.observe.settings.observe.progressive_tree,
                    "Progressive tree",
                )
                .changed();
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Starts at the project root and retains each level as you reveal the next.",
                    )
                    .small()
                    .color(MUTED),
                )
                .wrap(),
            );
            if progressive_changed {
                preferences_changed = true;
                if self.observe.settings.observe.progressive_tree {
                    self.observe.focus_path = std::path::PathBuf::new();
                    self.observe.progressive_path = std::path::PathBuf::new();
                    self.observe.selection =
                        Some(ObserveSelection::Directory(std::path::PathBuf::new()));
                    self.observe.settings.observe.depth = 1;
                    self.observe.reset_camera();
                }
            }
        }
        preferences_changed |= ui
            .checkbox(
                &mut self.observe.settings.observe.show_connections,
                "Show connecting lines",
            )
            .changed();
        preferences_changed |= ui
            .checkbox(
                &mut self.observe.settings.observe.show_low_confidence,
                "Show low-confidence links",
            )
            .changed();
        preferences_changed |= ui
            .checkbox(
                &mut self.observe.settings.observe.show_actions_panel,
                "Show actions",
            )
            .changed();
        ui.separator();
        let colors = self.observe.settings.observe.colors.clone();
        preferences_changed |= filters::show_category_toggles(
            ui,
            &mut self.observe.settings.observe.visibility,
            &colors,
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Fit view").clicked() {
                self.observe.reset_camera();
            }
            if self.observe.settings.observe.view == ObserveViewKind::Topology
                && ui.button("Expand all levels").clicked()
            {
                self.observe.focus_path = std::path::PathBuf::new();
                self.observe.selection =
                    Some(ObserveSelection::Directory(std::path::PathBuf::new()));
                self.observe.settings.observe.depth =
                    topology::maximum_depth(snapshot, &self.observe.focus_path);
                self.observe.settings.observe.progressive_tree = false;
                self.observe.progressive_path = std::path::PathBuf::new();
                self.observe.reset_camera();
                preferences_changed = true;
            }
            if ui.button("Project root").clicked() {
                self.observe.focus_path = std::path::PathBuf::new();
                self.observe.progressive_path = std::path::PathBuf::new();
                self.observe.selection =
                    Some(ObserveSelection::Directory(std::path::PathBuf::new()));
                if self.observe.settings.observe.progressive_tree {
                    self.observe.settings.observe.depth = 1;
                    preferences_changed = true;
                }
                self.observe.reset_camera();
            }
            if ui.button("Customize colors").clicked() {
                self.observe.open_palette_editor();
            }
        });
        if preferences_changed {
            self.persist_observe_settings(false);
        }
    }

    fn observe_breadcrumb_section(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                widgets::section_title(ui, "Breadcrumbs");
                if let Some(action) = breadcrumbs::show(
                    ui,
                    snapshot,
                    &self.observe,
                    self.selected_file.as_deref(),
                ) {
                    self.apply_breadcrumb(action);
                }
            });
    }

    fn observe_graph_section(&mut self, ui: &mut egui::Ui, graph: &VisualGraph) {
        let colors = self.observe.settings.observe.colors.clone();
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                widgets::section_title(ui, "Graph view");
                ui.add(
                    egui::Label::new(
                        RichText::new(self.observe.settings.observe.view.label())
                            .small()
                            .color(MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Zoom out").clicked() {
                        self.observe.zoom = (self.observe.zoom / 1.15).clamp(0.45, 2.2);
                        self.observe.fit_requested = false;
                    }
                    ui.label(format!("{:.0}%", self.observe.zoom * 100.0));
                    if ui.button("Zoom in").clicked() {
                        self.observe.zoom = (self.observe.zoom * 1.15).clamp(0.45, 2.2);
                        self.observe.fit_requested = false;
                    }
                    if ui.button("Fit graph").clicked() {
                        self.observe.reset_camera();
                    }
                    ui.label(
                        RichText::new("The mouse wheel scrolls the page; zoom changes only here.")
                            .small()
                            .color(MUTED),
                    );
                });
                ui.add_space(6.0);
                let canvas_height = if ui.available_width() < 600.0 {
                    420.0_f32
                } else {
                    560.0_f32
                };
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width().max(1.0), canvas_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| canvas::show(ui, graph, &mut self.observe, &colors),
                );
                ui.add_space(12.0);
            });
    }

    fn finish_observe_interactions(
        &mut self,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        self.synchronize_observe_selection(snapshot);
        if self.observe.settings_dirty {
            self.observe.settings_dirty = false;
            self.persist_observe_settings(false);
        }
        let Some(file_id) = self.observe.pending_open_file.take() else {
            return;
        };
        let Some(file) = snapshot.file(&file_id) else {
            self.observe.action_message =
                Some("The double-clicked file is no longer present.".to_owned());
            return;
        };
        self.load_editor(&file.relative_path);
        self.current_view = View::Editor;
    }

    fn synchronize_observe_selection(
        &mut self,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        match self.observe.selection.as_ref() {
            Some(ObserveSelection::File(file_id)) => {
                self.selected_file = Some(file_id.clone());
                self.selected_symbol = None;
            }
            Some(ObserveSelection::Symbol(symbol_id)) => {
                self.selected_symbol = Some(symbol_id.clone());
                self.selected_file = snapshot
                    .symbols
                    .iter()
                    .find(|symbol| symbol.id.as_str() == symbol_id.as_str())
                    .map(|symbol| symbol.file_id.clone());
            }
            Some(ObserveSelection::Reference(edge_id))
            | Some(ObserveSelection::UnresolvedReference(edge_id)) => {
                if let Some(edge) = snapshot
                    .references
                    .iter()
                    .find(|edge| edge.id.as_str() == edge_id.as_str())
                {
                    self.selected_file = Some(edge.source_file.clone());
                    self.selected_symbol = edge.source_symbol.clone();
                }
            }
            Some(ObserveSelection::Directory(_)) => {
                self.selected_file = None;
                self.selected_symbol = None;
            }
            None => {}
        }
    }

    fn observe_palette_editor(&mut self, context: &egui::Context) {
        let action = palette::show_editor(
            context,
            &mut self.observe.palette_editor_open,
            &mut self.observe.palette_draft,
        );
        match action {
            palette::PaletteAction::None => {}
            palette::PaletteAction::Save => {
                self.observe.settings.observe.colors = self.observe.palette_draft.clone();
                self.observe.palette_editor_open = false;
                self.persist_observe_settings(false);
            }
            palette::PaletteAction::Cancel => {
                self.observe.palette_editor_open = false;
                self.observe.palette_draft = self.observe.settings.observe.colors.clone();
            }
        }
    }

    fn apply_breadcrumb(&mut self, action: breadcrumbs::BreadcrumbAction) {
        match action {
            breadcrumbs::BreadcrumbAction::FocusDirectory(path) => {
                self.observe.settings.observe.view = ObserveViewKind::Topology;
                self.observe.settings.observe.progressive_tree = false;
                self.observe.focus_path = path.clone();
                self.observe.progressive_path = std::path::PathBuf::new();
                self.observe.selection = Some(ObserveSelection::Directory(path));
                self.observe.reset_camera();
                self.persist_observe_settings(false);
            }
            breadcrumbs::BreadcrumbAction::SelectFile(file_id) => {
                self.selected_file = Some(file_id.clone());
                self.observe.selection = Some(ObserveSelection::File(file_id));
                self.observe.reset_camera();
            }
        }
    }

    fn build_observe_graph(&self, snapshot: &observatory_domain::ProjectSnapshot) -> VisualGraph {
        let graph = match self.observe.settings.observe.view {
            ObserveViewKind::Topology => topology::build(
                snapshot,
                &self.observe.focus_path,
                self.observe.settings.observe.depth,
                &self.observe.search,
                self.observe
                    .settings
                    .observe
                    .progressive_tree
                    .then_some(self.observe.progressive_path.as_path()),
            ),
            ObserveViewKind::Symbols => symbols::build(
                snapshot,
                self.selected_file.as_deref(),
                self.observe.settings.observe.show_low_confidence,
                &self.observe.search,
            ),
            ObserveViewKind::Dependencies => dependencies::build(
                snapshot,
                self.selected_file.as_deref(),
                self.observe.settings.observe.depth,
                self.observe.settings.observe.show_low_confidence,
                &self.observe.search,
            ),
        };
        filters::apply(graph, &self.observe.settings.observe.visibility)
    }

    fn persist_observe_settings(&mut self, rescan: bool) {
        let Some(root) = self.root.as_ref() else {
            return;
        };
        match save_project_settings(root, &self.observe.settings) {
            Ok(()) => {
                self.observe.message = Some("Project-specific Observe settings saved".to_owned());
                if rescan {
                    self.request_scan();
                }
            }
            Err(error) => {
                self.observe.message = Some(format!("Could not save project settings: {error}"));
                self.status = "Project settings were not saved".to_owned();
            }
        }
    }
}
