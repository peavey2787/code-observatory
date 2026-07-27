use eframe::egui::{self, RichText};
use observatory_project_state::ObserveViewKind;

use super::{custom_categories, filters, model::ObserveSelection, topology};
use crate::{app::ObservatoryApp, theme::MUTED};

impl ObservatoryApp {
    pub(super) fn observe_settings_content(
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
                            "Starts at the project root and reveals one next layer per folder ",
                            "click, with no maximum."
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
                    self.observe.progressive_path = std::path::PathBuf::new();
                    self.observe.progressive_visible_depth = 1;
                    self.observe.selection =
                        Some(ObserveSelection::Directory(std::path::PathBuf::new()));
                    self.observe.reset_camera();
                }
            }
        }

        let uses_layers = self.observe.settings.observe.view == ObserveViewKind::Dependencies
            || (self.observe.settings.observe.view == ObserveViewKind::Topology
                && !self.observe.settings.observe.progressive_tree);
        if uses_layers {
            let maximum_layers =
                if self.observe.settings.observe.view == ObserveViewKind::Topology {
                    topology::maximum_depth(snapshot, &self.observe.focus_path)
                } else {
                    snapshot.files.len().max(1)
                };
            ui.horizontal_wrapped(|ui| {
                ui.label("Layers shown");
                preferences_changed |= ui
                    .add(
                        egui::DragValue::new(&mut self.observe.settings.observe.layers_shown)
                            .range(1..=maximum_layers)
                            .speed(0.15),
                    )
                    .changed();
            });
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "One is the simple default; increase it to inspect several layers at once.",
                    )
                    .small()
                    .color(MUTED),
                )
                .wrap(),
            );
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
        {
            let preferences = &mut self.observe.settings.observe;
            preferences_changed |= filters::show_category_toggles(
                ui,
                &mut preferences.visibility,
                &colors,
                &mut preferences.custom_file_categories,
            );
            ui.add_space(8.0);
            preferences_changed |=
                custom_categories::show(ui, &mut preferences.custom_file_categories);
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Fit view").clicked() {
                self.observe.reset_camera();
            }
            if self.observe.settings.observe.view == ObserveViewKind::Topology
                && ui.button("Show all layers").clicked()
            {
                self.observe.focus_path = std::path::PathBuf::new();
                self.observe.selection =
                    Some(ObserveSelection::Directory(std::path::PathBuf::new()));
                self.observe.settings.observe.layers_shown =
                    topology::maximum_depth(snapshot, &self.observe.focus_path);
                self.observe.settings.observe.progressive_tree = false;
                self.observe.progressive_path = std::path::PathBuf::new();
                self.observe.progressive_visible_depth = 1;
                self.observe.reset_camera();
                preferences_changed = true;
            }
            if ui.button("Project root").clicked() {
                self.observe.focus_path = std::path::PathBuf::new();
                self.observe.progressive_path = std::path::PathBuf::new();
                self.observe.progressive_visible_depth = 1;
                self.observe.selection =
                    Some(ObserveSelection::Directory(std::path::PathBuf::new()));
                self.observe.reset_camera();
            }
            if ui.button("Customize built-in colors").clicked() {
                self.observe.open_palette_editor();
            }
        });
        if preferences_changed {
            self.persist_observe_settings(false);
        }
    }
}
