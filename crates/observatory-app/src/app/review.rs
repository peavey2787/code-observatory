use eframe::egui::{self, RichText};

use super::{ObservatoryApp, View};
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn review_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(ui, "Continuous review", "Guardrail violations, parser gaps, structure drift, and regression risks sorted by severity.");
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };
        if !snapshot.validation_runs.is_empty() {
            widgets::section_title(ui, "Validation commands");
            for run in &snapshot.validation_runs {
                let color = match run.status {
                    observatory_domain::ValidationStatus::Passed => crate::theme::GOOD,
                    observatory_domain::ValidationStatus::Failed => crate::theme::DANGER,
                    observatory_domain::ValidationStatus::TimedOut
                    | observatory_domain::ValidationStatus::Unavailable => crate::theme::WARNING,
                };
                egui::CollapsingHeader::new(format!(
                    "{} — {} ({} ms)",
                    run.name,
                    run.status.label(),
                    run.duration_ms
                ))
                .default_open(run.status != observatory_domain::ValidationStatus::Passed)
                .show(ui, |ui| {
                    widgets::badge(ui, run.status.label(), color);
                    if run.output.trim().is_empty() {
                        ui.label(RichText::new("No command output").small().color(MUTED));
                    } else {
                        let mut output = run.output.clone();
                        ui.add(
                            egui::TextEdit::multiline(&mut output)
                                .font(egui::TextStyle::Monospace)
                                .desired_rows(8)
                                .desired_width(f32::INFINITY)
                                .interactive(false),
                        );
                    }
                });
            }
            ui.add_space(14.0);
        }
        ui.horizontal(|ui| {
            ui.label("Filter");
            ui.add(egui::TextEdit::singleline(&mut self.alert_search).hint_text("title, message, or path…").desired_width(340.0));
            ui.label(RichText::new(format!("{} active", snapshot.alerts.len())).color(MUTED));
        });
        ui.add_space(10.0);
        let query = self.alert_search.to_ascii_lowercase();
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut shown = 0;
            for alert in snapshot.alerts.iter().filter(|alert| {
                query.is_empty()
                    || alert.title.to_ascii_lowercase().contains(&query)
                    || alert.message.to_ascii_lowercase().contains(&query)
                    || alert.evidence.path.as_ref().is_some_and(|path| path.to_string_lossy().to_ascii_lowercase().contains(&query))
            }) {
                shown += 1;
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        widgets::severity_badge(ui, alert.severity);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&alert.title).strong());
                            ui.label(&alert.message);
                            if let Some(path) = &alert.evidence.path {
                                ui.label(RichText::new(path.display().to_string()).monospace().small().color(MUTED));
                            }
                            if alert.evidence.file_id.is_some() && ui.small_button("Show in code map").clicked() {
                                self.selected_file = alert.evidence.file_id.clone();
                                self.selected_symbol = alert.evidence.symbol_id.clone();
                                self.current_view = View::Explorer;
                            }
                        });
                    });
                });
                ui.add_space(7.0);
            }
            if shown == 0 {
                widgets::empty_state(ui, "No matching alerts", "The current review queue has no items matching this filter.");
            }
        });
    }
}
