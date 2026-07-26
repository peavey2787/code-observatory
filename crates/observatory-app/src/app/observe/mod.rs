mod actions;
mod breadcrumbs;
mod canvas;
mod clipboard;
mod dependencies;
mod file_manager;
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
        widgets::page_title(
            ui,
            "Observe",
            concat!(
                "Start with the architecture, then drill into symbols and dependency links ",
                "without losing project context."
            ),
        );
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };

        self.observe_settings(ui, &snapshot);
        if let Some(action) = breadcrumbs::show(
            ui,
            &snapshot,
            &self.observe,
            self.selected_file.as_deref(),
        ) {
            self.apply_breadcrumb(action);
        }
        if let Some(message) = &self.observe.message {
            ui.add(egui::Label::new(RichText::new(message).color(MUTED)).wrap());
        }
        ui.add_space(8.0);

        let graph = self.build_observe_graph(&snapshot);
        let colors = self.observe.settings.observe.colors.clone();
        if ui.available_width() < 940.0 {
            self.observe_narrow_layout(ui, &snapshot, &graph, &colors);
        } else {
            self.observe_wide_layout(ui, &snapshot, &graph, &colors);
        }
        self.finish_observe_interactions(&snapshot);
        self.observe_palette_editor(ui.ctx());
    }

    fn observe_settings(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        let mut preferences_changed = false;
        egui::CollapsingHeader::new("Filters and view settings")
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for view in [
                        ObserveViewKind::Topology,
                        ObserveViewKind::Symbols,
                        ObserveViewKind::Dependencies,
                    ] {
                        if ui
                            .selectable_label(
                                self.observe.settings.observe.view == view,
                                view.label(),
                            )
                            .clicked()
                        {
                            self.observe.set_view(view);
                            preferences_changed = true;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label("Find");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.observe.search)
                            .hint_text("folder, file, role, or symbol…")
                            .desired_width(ui.available_width().min(280.0)),
                    );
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
                                concat!(
                                    "Off focuses one folder at a time. On starts at the project ",
                                    "root and retains each level as you reveal the next one."
                                ),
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
                            self.observe.selection = Some(ObserveSelection::Directory(
                                std::path::PathBuf::new(),
                            ));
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
                        "Show selection actions panel",
                    )
                    .changed();
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Fit view").clicked() {
                        self.observe.reset_camera();
                    }
                    if self.observe.settings.observe.view == ObserveViewKind::Topology
                        && ui.button("Expand all levels").clicked()
                    {
                        self.observe.focus_path = std::path::PathBuf::new();
                        self.observe.selection = Some(ObserveSelection::Directory(
                            std::path::PathBuf::new(),
                        ));
                        self.observe.settings.observe.depth =
                            topology::maximum_depth(snapshot, &self.observe.focus_path);
                        self.observe.settings.observe.progressive_tree = true;
                        self.observe.reset_camera();
                        preferences_changed = true;
                    }
                    if ui.button("Project root").clicked() {
                        self.observe.focus_path = std::path::PathBuf::new();
                        self.observe.selection = Some(ObserveSelection::Directory(
                            std::path::PathBuf::new(),
                        ));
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
            });
        if preferences_changed {
            self.persist_observe_settings(false);
        }
    }

    fn observe_narrow_layout(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        graph: &VisualGraph,
        colors: &observatory_project_state::ObserveColors,
    ) {
        egui::ScrollArea::vertical()
            .id_salt("observe-responsive-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let canvas_height = 480.0_f32.max(ui.available_width() * 0.58);
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width(), canvas_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| canvas::show(ui, graph, &mut self.observe, colors),
                );
                if self.observe.settings.observe.show_actions_panel {
                    ui.add_space(10.0);
                    egui::Frame::group(ui.style())
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(1.0));
                            ui.set_min_height(320.0);
                            self.observe_actions_panel(ui, snapshot, false);
                        });
                    ui.add_space(12.0);
                }
            });
    }

    fn observe_wide_layout(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        graph: &VisualGraph,
        colors: &observatory_project_state::ObserveColors,
    ) {
        let available = ui.available_size();
        let right_padding = 12.0_f32;
        let bottom_padding = 12.0_f32;
        let usable_height = (available.y - bottom_padding).max(1.0);
        if !self.observe.settings.observe.show_actions_panel {
            ui.allocate_ui_with_layout(
                egui::Vec2::new((available.x - right_padding).max(1.0), usable_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| canvas::show(ui, graph, &mut self.observe, colors),
            );
            return;
        }
        let gap = 10.0_f32;
        let usable_width = (available.x - right_padding).max(1.0);
        let actions_width = 360.0_f32.min((usable_width * 0.36).max(300.0));
        let canvas_width = (usable_width - actions_width - gap).max(240.0);
        ui.allocate_ui_with_layout(
            egui::Vec2::new(usable_width, usable_height),
            egui::Layout::left_to_right(egui::Align::TOP),
            |ui| {
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(canvas_width, usable_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| canvas::show(ui, graph, &mut self.observe, colors),
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(actions_width, usable_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::group(ui.style())
                            .inner_margin(egui::Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_width((actions_width - 24.0).max(1.0));
                                ui.set_height((usable_height - 24.0).max(1.0));
                                self.observe_actions_panel(ui, snapshot, true);
                            });
                    },
                );
            },
        );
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
                self.observe.focus_path = path.clone();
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
        match self.observe.settings.observe.view {
            ObserveViewKind::Topology => topology::build(
                snapshot,
                &self.observe.focus_path,
                self.observe.settings.observe.depth,
                &self.observe.search,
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
        }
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
