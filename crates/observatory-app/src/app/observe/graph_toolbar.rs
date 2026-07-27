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
                    self.observe.expanded_directories = topology::all_expandable_directories(
                        snapshot,
                        &self.observe.focus_path,
                    );
                    self.observe.selection = Some(ObserveSelection::Directory(
                        self.observe.focus_path.clone(),
                    ));
                    self.observe.reset_camera();
                }
                if ui
                    .add_sized([104.0, 34.0], egui::Button::new("Project root"))
                    .clicked()
                {
                    self.observe
                        .set_topology_focus(std::path::PathBuf::new());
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
    }
}
