mod canvas;
mod dependencies;
mod inspector;
mod model;
mod symbols;
mod topology;

use eframe::egui::{self, RichText};
use observatory_project_state::{ObserveViewKind, save_project_settings};

pub(crate) use model::ObserveState;
use model::VisualGraph;

use super::ObservatoryApp;
use crate::{
    theme::MUTED,
    widgets,
};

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
                    .desired_width(260.0),
            );
            if ui.button("Fit view").clicked() {
                self.observe.reset_camera();
            }
            if self.observe.settings.observe.view == ObserveViewKind::Topology
                && !self.observe.focus_path.as_os_str().is_empty()
                && ui.button("Up one level").clicked()
            {
                self.observe.focus_path.pop();
                self.observe.selection = None;
                self.observe.reset_camera();
            }
        });
        if preferences_changed {
            self.persist_observe_settings(false);
        }
        if let Some(message) = &self.observe.message {
            ui.label(RichText::new(message).small().color(MUTED));
        }
        ui.add_space(8.0);

        let graph = self.build_observe_graph(&snapshot);
        let available = ui.available_size();
        ui.allocate_ui_with_layout(
            available,
            egui::Layout::left_to_right(egui::Align::TOP),
            |ui| {
                let inspector_width = 330.0_f32.min((available.x * 0.34).max(280.0));
                ui.allocate_ui_with_layout(
                    egui::Vec2::new((available.x - inspector_width - 10.0).max(320.0), available.y),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| canvas::show(ui, &graph, &mut self.observe),
                );
                ui.add_space(10.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(inspector_width);
                    ui.set_height(available.y - 4.0);
                    self.observe_inspector(ui, &snapshot);
                });
            },
        );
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
