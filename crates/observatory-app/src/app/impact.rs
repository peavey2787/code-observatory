use eframe::egui::{self, RichText};
use observatory_domain::ImpactItem;

use super::ObservatoryApp;
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn impact_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(ui, "Change impact", "See which public APIs, behaviors, callers, and tests are affected by the current Git changes.");
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };
        if !snapshot.git.dirty {
            widgets::empty_state(ui, "Working tree is clean", "Impact appears as soon as Git reports a changed or untracked file.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            widgets::metric_card(ui, "Changed files", snapshot.affected.changed_files.len(), "direct Git changes");
            widgets::metric_card(ui, "Public APIs", snapshot.affected.public_apis.len(), "exact changed exports");
            widgets::metric_card(ui, "Behaviors", snapshot.affected.behaviors.len(), "changed definitions");
            widgets::metric_card(ui, "Callers", snapshot.affected.callers.len(), "graph and history links");
            widgets::metric_card(ui, "Tests", snapshot.affected.tests.len(), "likely validation surface");
        });
        ui.add_space(16.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            impact_group(ui, "Public API surface", &snapshot.affected.public_apis);
            impact_group(ui, "Changed behavior", &snapshot.affected.behaviors);
            impact_group(ui, "Dependent callers", &snapshot.affected.callers);
            impact_group(ui, "Tests to run", &snapshot.affected.tests);
            widgets::section_title(ui, "Changed files");
            for path in &snapshot.affected.changed_files {
                ui.label(RichText::new(path.display().to_string()).monospace());
            }
        });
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
            ui.horizontal(|ui| {
                widgets::confidence_badge(ui, item.confidence);
                ui.vertical(|ui| {
                    let title = item.symbol.as_ref().map_or_else(
                        || item.path.display().to_string(),
                        |symbol| format!("{} — {symbol}", item.path.display()),
                    );
                    ui.label(RichText::new(title).strong());
                    ui.label(RichText::new(&item.reason).small().color(MUTED));
                });
            });
        });
        ui.add_space(5.0);
    }
    ui.add_space(10.0);
}
