use eframe::egui::{self, RichText};
use observatory_project_state::ObserveViewKind;

use super::{custom_categories, filters, hidden_items};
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
            ui.add_space(8.0);
            {
                let preferences = &mut self.observe.settings.observe;
                preferences_changed |= filters::show_quick_filters(
                    ui,
                    &mut preferences.quick_filter,
                    &mut preferences.visibility,
                    &mut preferences.custom_file_categories,
                );
            }
            ui.add_space(8.0);
            ui.label(RichText::new("Topology view mode").strong());
            ui.add(
                egui::Label::new(
                    RichText::new(
                        concat!(
                            "Progressive tree expansion is always branch-based. Click any folder ",
                            "to add its own child section; click it again or use the section × ",
                            "button to collapse that branch."
                        ),
                    )
                    .small()
                    .color(MUTED),
                )
                .wrap(),
            );
        }

        let uses_layers = self.observe.settings.observe.view == ObserveViewKind::Dependencies;
        if uses_layers {
            let maximum_layers = snapshot.files.len().max(1);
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
        ui.add_space(8.0);
        hidden_items::toggle_button(
            ui,
            &mut self.observe.hidden_items_open,
            self.observe.settings.observe.hidden_nodes.len(),
        );
        if preferences_changed {
            self.persist_observe_settings(false);
        }
    }
}
