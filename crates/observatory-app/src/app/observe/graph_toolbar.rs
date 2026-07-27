use eframe::egui;
use observatory_project_state::ObserveViewKind;

use super::{model::ObserveSelection, topology};
use crate::app::ObservatoryApp;

impl ObservatoryApp {
    pub(super) fn observe_graph_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        let mut preferences_changed = false;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_sized([88.0, 34.0], egui::Button::new("Zoom out"))
                .clicked()
            {
                self.observe.zoom = (self.observe.zoom / 1.15).clamp(0.45, 2.2);
                self.observe.fit_requested = false;
            }
            ui.add_sized(
                [58.0, 34.0],
                egui::Label::new(format!("{:.0}%", self.observe.zoom * 100.0)),
            );
            if ui
                .add_sized([88.0, 34.0], egui::Button::new("Zoom in"))
                .clicked()
            {
                self.observe.zoom = (self.observe.zoom * 1.15).clamp(0.45, 2.2);
                self.observe.fit_requested = false;
            }
            if ui
                .add_sized([88.0, 34.0], egui::Button::new("Fit view"))
                .clicked()
            {
                self.observe.reset_camera();
            }

            if self.observe.settings.observe.view == ObserveViewKind::Topology {
                if ui
                    .add_sized([132.0, 34.0], egui::Button::new("Expand all levels"))
                    .clicked()
                {
                    self.observe.focus_path = std::path::PathBuf::new();
                    self.observe.selection = Some(ObserveSelection::Directory(
                        std::path::PathBuf::new(),
                    ));
                    self.observe.settings.observe.layers_shown =
                        topology::maximum_depth(snapshot, &self.observe.focus_path);
                    self.observe.settings.observe.progressive_tree = false;
                    self.observe.progressive_path = std::path::PathBuf::new();
                    self.observe.progressive_visible_depth = 1;
                    self.observe.reset_camera();
                    preferences_changed = true;
                }
                if ui
                    .add_sized([104.0, 34.0], egui::Button::new("Project root"))
                    .clicked()
                {
                    self.observe.focus_path = std::path::PathBuf::new();
                    self.observe.progressive_path = std::path::PathBuf::new();
                    self.observe.progressive_visible_depth = 1;
                    self.observe.selection = Some(ObserveSelection::Directory(
                        std::path::PathBuf::new(),
                    ));
                    self.observe.reset_camera();
                }
            }

            if ui
                .add_sized(
                    [132.0, 34.0],
                    egui::Button::new(format!(
                        "Hidden items ({})",
                        self.observe.settings.observe.hidden_nodes.len()
                    )),
                )
                .clicked()
            {
                self.observe.hidden_items_open = !self.observe.hidden_items_open;
            }

            if ui
                .add_sized([126.0, 34.0], egui::Button::new("Customize colors"))
                .clicked()
            {
                self.observe.open_palette_editor();
            }
        });

        if preferences_changed {
            self.persist_observe_settings(false);
        }
    }
}
