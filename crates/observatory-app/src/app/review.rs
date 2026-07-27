use std::path::Path;

use eframe::egui::{self, RichText};

use super::{ObservatoryApp, View};
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn review_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(
            ui,
            "Continuous review",
            "Guardrail violations, parser gaps, structure drift, and regression risks sorted by severity.",
        );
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
                        let output_width = ui.available_width().max(1.0);
                        egui::ScrollArea::both()
                            .id_salt(("validation-output", &run.name))
                            .auto_shrink([false, false])
                            .max_height(180.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::multiline(&mut output)
                                        .font(egui::TextStyle::Monospace)
                                        .desired_rows(8)
                                        .desired_width(output_width)
                                        .interactive(false),
                                );
                            });
                    }
                });
            }
            ui.add_space(14.0);
        }
        let filter_width = ui.available_width().min(420.0).max(120.0);
        if ui.available_width() < 520.0 {
            ui.label("Filter");
            ui.add(
                egui::TextEdit::singleline(&mut self.alert_search)
                    .hint_text("title, message, or path…")
                    .desired_width(ui.available_width().max(120.0)),
            );
            ui.label(RichText::new(format!("{} active", snapshot.alerts.len())).color(MUTED));
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label("Filter");
                ui.add(
                    egui::TextEdit::singleline(&mut self.alert_search)
                        .hint_text("title, message, or path…")
                        .desired_width(filter_width),
                );
                ui.label(
                    RichText::new(format!("{} active", snapshot.alerts.len())).color(MUTED),
                );
            });
        }
        ui.add_space(10.0);
        let query = self.alert_search.to_ascii_lowercase();
        let mut shown = 0;
        for alert in snapshot.alerts.iter().filter(|alert| {
                query.is_empty()
                    || alert.title.to_ascii_lowercase().contains(&query)
                    || alert.message.to_ascii_lowercase().contains(&query)
                    || alert.evidence.path.as_ref().is_some_and(|path| {
                        path.to_string_lossy()
                            .to_ascii_lowercase()
                            .contains(&query)
                    })
            }) {
                shown += 1;
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        widgets::severity_badge(ui, alert.severity);
                        ui.vertical(|ui| {
                            ui.add(
                                egui::Label::new(RichText::new(&alert.title).strong()).wrap(),
                            );
                            ui.add(egui::Label::new(&alert.message).wrap());
                            if let Some(path) = &alert.evidence.path {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(path.display().to_string())
                                            .monospace()
                                            .color(MUTED),
                                    )
                                    .wrap(),
                                );
                            }
                            if let Some(file_id) = alert.evidence.file_id.as_ref()
                                && ui.small_button("Show in Observe").clicked()
                            {
                                if let Some(file) = snapshot.file(file_id) {
                                    self.selected_file = Some(file.id.clone());
                                    self.selected_symbol = alert.evidence.symbol_id.clone();
                                    self.observe.search.clear();
                                    self.observe.force_visible_path =
                                        Some(file.relative_path.clone());
                                    self.observe.settings.observe.view =
                                        observatory_project_state::ObserveViewKind::Topology;
                                    self.observe.selection = Some(
                                        crate::app::observe::ObserveSelection::File(
                                            file.id.clone(),
                                        ),
                                    );
                                    if self.observe.settings.observe.progressive_tree {
                                        self.observe.focus_path = std::path::PathBuf::new();
                                        self.observe.progressive_path =
                                            file.relative_path.clone();
                                        self.observe.progressive_visible_depth = file
                                            .relative_path
                                            .components()
                                            .count()
                                            .saturating_add(1);
                                    } else {
                                        self.observe.focus_path = file
                                            .relative_path
                                            .parent()
                                            .map_or_else(
                                                std::path::PathBuf::new,
                                                Path::to_path_buf,
                                            );
                                        self.observe.settings.observe.layers_shown = 1;
                                    }
                                    self.observe.reset_camera();
                                    self.current_view = View::Observe;
                                }
                            }
                        });
                    });
                });
                ui.add_space(7.0);
            }
        if shown == 0 {
            widgets::empty_state(
                ui,
                "No matching alerts",
                "The current review queue has no items matching this filter.",
            );
        }
    }
}
