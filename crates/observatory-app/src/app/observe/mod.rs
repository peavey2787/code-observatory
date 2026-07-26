mod breadcrumbs;
mod canvas;
mod dependencies;
mod inspector;
mod model;
mod palette;
mod symbols;
mod topology;

use eframe::egui::{self, RichText};
use observatory_project_state::{ObserveViewKind, save_project_settings};

pub(crate) use model::ObserveState;
use model::{ObserveSelection, VisualGraph};

use super::ObservatoryApp;
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn observe_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(
            ui,
            "Observe",
            "Start with the architecture, then drill into symbols and dependency links without losing project context.",
        );
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };

        self.observe_controls(ui);
        if let Some(action) = breadcrumbs::show(
            ui,
            &snapshot,
            &self.observe,
            self.selected_file.as_deref(),
        ) {
            self.apply_breadcrumb(action);
        }
        if let Some(message) = &self.observe.message {
            ui.label(RichText::new(message).color(MUTED));
        }
        ui.add_space(8.0);

        let graph = self.build_observe_graph(&snapshot);
        let colors = self.observe.settings.observe.colors.clone();
        if ui.available_width() < 940.0 {
            egui::ScrollArea::vertical()
                .id_salt("observe-responsive-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let canvas_height = 480.0_f32.max(ui.available_width() * 0.58);
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(ui.available_width(), canvas_height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| canvas::show(ui, &graph, &mut self.observe, &colors),
                    );
                    ui.add_space(10.0);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_min_height(320.0);
                        self.observe_inspector(ui, &snapshot);
                    });
                });
        } else {
            self.observe_wide_layout(ui, &snapshot, &graph, &colors);
        }

        self.observe_palette_editor(ui.ctx());
    }

    fn observe_controls(&mut self, ui: &mut egui::Ui) {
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
            ui.separator();
            ui.label("Depth");
            preferences_changed |= ui
                .add(
                    egui::DragValue::new(&mut self.observe.settings.observe.depth)
                        .range(1..=8)
                        .speed(0.15),
                )
                .changed();
            preferences_changed |= ui
                .checkbox(
                    &mut self.observe.settings.observe.show_low_confidence,
                    "Show low-confidence links",
                )
                .changed();
            ui.separator();
            ui.label("Find");
            ui.add(
                egui::TextEdit::singleline(&mut self.observe.search)
                    .hint_text("folder, file, role, or symbol…")
                    .desired_width(240.0),
            );
            if ui.button("Fit view").clicked() {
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

    fn observe_wide_layout(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        graph: &VisualGraph,
        colors: &observatory_project_state::ObserveColors,
    ) {
        let available = ui.available_size();
        let inspector_width = 340.0_f32.min((available.x * 0.34).max(290.0));
        ui.allocate_ui_with_layout(
            available,
            egui::Layout::left_to_right(egui::Align::TOP),
            |ui| {
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(
                        (available.x - inspector_width - 10.0).max(240.0),
                        available.y.max(1.0),
                    ),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| canvas::show(ui, graph, &mut self.observe, colors),
                );
                ui.add_space(10.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(inspector_width);
                    ui.set_height(available.y.max(1.0));
                    self.observe_inspector(ui, snapshot);
                });
            },
        );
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
