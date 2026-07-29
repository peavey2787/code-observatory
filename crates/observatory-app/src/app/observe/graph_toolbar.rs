use std::{collections::BTreeSet, path::PathBuf};

use eframe::egui;
use observatory_domain::AuditScope;
use observatory_project_state::ObserveViewKind;

use super::model::{ObservePopout, ObserveSelection};
use crate::{app::ObservatoryApp, theme::MUTED};

impl ObservatoryApp {
    pub(super) fn observe_graph_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        allow_popout: bool,
        allow_tree_navigation: bool,
        expansion_roots: Option<&BTreeSet<PathBuf>>,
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

            if allow_tree_navigation && self.observe.settings.observe.view == ObserveViewKind::Topology {
                if ui
                    .add_sized([112.0, 34.0], egui::Button::new("Re-align tree"))
                    .on_hover_text(
                        "Discard manual branch positions and restore the automatic tree layout",
                    )
                    .clicked()
                {
                    self.observe.realign_tree();
                }
                if let Some((completed, total)) = self.observe.expansion_progress() {
                    if ui
                        .add_sized(
                            [168.0, 34.0],
                            egui::Button::new(format!("Cancel expansion {completed}/{total}")),
                        )
                        .on_hover_text("Stop the incremental expansion without collapsing folders already opened")
                        .clicked()
                    {
                        self.observe.cancel_expand_all();
                    }
                } else if ui
                    .add_sized([132.0, 34.0], egui::Button::new("Expand all levels"))
                    .on_hover_text(
                        "Incrementally expand every folder in the active graph scope without blocking the UI",
                    )
                    .clicked()
                {
                    let roots = expansion_roots.map_or_else(
                        || vec![self.observe.focus_path.clone()],
                        |roots| roots.iter().cloned().collect(),
                    );
                    let paths = self.topology_cache.expandable_under(snapshot, &roots);
                    self.observe.start_expand_all(paths);
                    self.observe.selection = Some(ObserveSelection::Directory(
                        self.observe.focus_path.clone(),
                    ));
                    self.observe.realign_tree();
                }
                if ui
                    .add_sized([104.0, 34.0], egui::Button::new("Project root"))
                    .clicked()
                {
                    self.observe.set_topology_focus(PathBuf::new());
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
                        "Open a separate graph window centered on the Ctrl-selected nodes",
                    )
                    .clicked()
                {
                    self.observe_popout = Some(ObservePopout::new(
                        self.observe.multi_selected_node_ids.clone(),
                        self.observe.expanded_directories.clone(),
                        self.observe.selection.clone(),
                        self.observe.multi_selected_node_ids.clone(),
                    ));
                }
                let selected_paths = self
                    .observe
                    .multi_selected_node_ids
                    .iter()
                    .filter_map(|id| id.strip_prefix("path:"))
                    .map(PathBuf::from)
                    .collect::<Vec<_>>();
                if ui
                    .add_enabled(
                        !selected_paths.is_empty(),
                        egui::Button::new("Inspect selected")
                            .min_size(egui::Vec2::new(128.0, 34.0)),
                    )
                    .on_hover_text("Open one layered audit for the selected file and folder scope")
                    .clicked()
                {
                    self.observe.pending_inspect = Some(AuditScope::SelectedNodes {
                        paths: selected_paths,
                    });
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
