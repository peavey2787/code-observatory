use eframe::egui::{self, RichText};
use observatory_domain::ImpactItem;

use super::ObservatoryApp;
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn impact_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(
            ui,
            "Change impact",
            "See which public APIs, behaviors, callers, and tests are affected by the current Git changes.",
        );
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };
        if !snapshot.git.dirty {
            widgets::empty_state(
                ui,
                "Working tree is clean",
                "Impact appears as soon as Git reports a changed or untracked file.",
            );
            return;
        }
        let impact_cards = [
            (
                "Changed files",
                snapshot.affected.changed_files.len(),
                "direct Git changes",
            ),
            (
                "Public APIs",
                snapshot.affected.public_apis.len(),
                "exact changed exports",
            ),
            (
                "Behaviors",
                snapshot.affected.behaviors.len(),
                "changed definitions",
            ),
            (
                "Callers",
                snapshot.affected.callers.len(),
                "graph and history links",
            ),
            (
                "Tests",
                snapshot.affected.tests.len(),
                "likely validation surface",
            ),
        ];
        widgets::responsive_grid(ui, 180.0, 4, &impact_cards, |ui, card| {
            widgets::metric_card(ui, card.0, card.1, card.2);
        });
        ui.add_space(16.0);
        impact_group(ui, "Public API surface", &snapshot.affected.public_apis);
        impact_group(ui, "Changed behavior", &snapshot.affected.behaviors);
        impact_group(ui, "Dependent callers", &snapshot.affected.callers);
        impact_group(ui, "Tests to run", &snapshot.affected.tests);
        widgets::section_title(ui, "Changed files");
        for path in &snapshot.affected.changed_files {
            ui.add(
                egui::Label::new(RichText::new(path.display().to_string()).monospace()).wrap(),
            );
        }
    }
}

fn impact_group(ui: &mut egui::Ui, title: &str, items: &[ImpactItem]) {
    widgets::section_title(ui, title);
    if items.is_empty() {
        ui.label(RichText::new("No items resolved.").color(MUTED));
        ui.add_space(10.0);
        return;
    }
    for item in items {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                widgets::confidence_badge(ui, item.confidence);
                ui.vertical(|ui| {
                    let title = item.symbol.as_ref().map_or_else(
                        || item.path.display().to_string(),
                        |symbol| format!("{} — {symbol}", item.path.display()),
                    );
                    ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                    ui.add(
                        egui::Label::new(RichText::new(&item.reason).color(MUTED)).wrap(),
                    );
                });
            });
        });
        ui.add_space(5.0);
    }
    ui.add_space(10.0);
}
