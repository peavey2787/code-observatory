use eframe::egui;
use observatory_project_state::ObserveViewKind;

use super::{
    model::{ObservePopout, ObserveSelection},
    topology,
};
use crate::{app::ObservatoryApp, theme::MUTED};

impl ObservatoryApp {
    pub(super) fn observe_graph_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        allow_popout: bool,
    ) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_sized([88.0, 34.0], egui::Button::new("Zoom out"))
                .clicked()
            {
                self.observe.zoom = (self.observe.zoom / 1.15).clamp(0.45, 2.2);
                self.observe.fit_requested = false;
                self.observe.pending_center_branch = None;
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
                self.observe.pending_center_branch = None;
            }
            if ui
                .add_sized([88.0, 34.0], egui::Button::new("Fit view"))
                .clicked()
            {
                self.observe.reset_camera();
            }

            if self.observe.settings.observe.view == ObserveViewKind::Topology {
                if ui
                    .add_sized([112.0, 34.0], egui::Button::new("Re-align tree"))
                    .on_hover_text(
                        "Discard manual branch positions and restore the automatic tree layout",
                    )
                    .clicked()
                {
                    self.observe.realign_tree();
                }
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
                    self.observe.realign_tree();
                }
                if ui
                    .add_sized([104.0, 34.0], egui::Button::new("Project root"))
                    .clicked()
                {
                    self.observe.set_topology_focus(std::path::PathBuf::new());
                }
            }

            if allow_popout {
                let selected = self.observe.multi_selected_node_ids.len();
                if ui
                    .add_enabled(
                        selected > 0,
                        egui::Button::new(format!("Pop out selected ({selected})"))
                            .min_size(egui::Vec2::new(154.0, 34.0)),
                    )
                    .on_hover_text(
                        "Open a separate graph window containing only the Ctrl-selected nodes",
                    )
                    .clicked()
                {
                    self.observe_popout = Some(ObservePopout::new(
                        self.observe.multi_selected_node_ids.clone(),
                    ));
                }
                if selected > 0
                    && ui
                        .add_sized([112.0, 34.0], egui::Button::new("Clear selected"))
                        .clicked()
                {
                    self.observe.clear_multi_selection();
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
        if allow_popout {
            ui.label(
                egui::RichText::new(
                    "Hold Left Ctrl while clicking nodes to select several without expanding folders.",
                )
                .small()
                .color(MUTED),
            );
        }
    }
}
