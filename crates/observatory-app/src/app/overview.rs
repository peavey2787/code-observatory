use eframe::egui::{self, RichText};
use observatory_domain::Severity;

use super::ObservatoryApp;
use crate::{theme::{DANGER, GOOD, MUTED, WARNING}, widgets};

impl ObservatoryApp {
    pub(crate) fn overview_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(ui, "System overview", "A live, repository-wide view of structure, quality, risk, and change.");
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            ui.label("Building the first snapshot…");
            return;
        };

        ui.horizontal_wrapped(|ui| {
            widgets::metric_card(ui, "Code", format_number(snapshot.metrics.code_lines), "logical source lines");
            widgets::metric_card(ui, "Symbols", format_number(snapshot.metrics.symbol_count), "definitions indexed");
            widgets::metric_card(ui, "Complexity", format!("{:.1}", snapshot.metrics.average_complexity), "average per function");
            widgets::metric_card(ui, "Readability", format!("{:.0}", snapshot.metrics.average_readability), "heuristic score / 100");
            widgets::metric_card(ui, "Duplication", format!("{:.1}%", snapshot.metrics.duplication_percent), "intra/cross-file shingles");
            widgets::metric_card(
                ui,
                "Coverage",
                snapshot.coverage.percent.map_or_else(|| "—".to_owned(), |value| format!("{value:.1}%")),
                if snapshot.coverage.available { "imported from LCOV" } else { "no LCOV report found" },
            );
        });

        if snapshot.trends.len() >= 2 {
            let previous = &snapshot.trends[snapshot.trends.len() - 2].metrics;
            let current = &snapshot.metrics;
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Since the prior distinct snapshot").small().color(MUTED));
                widgets::badge(
                    ui,
                    &format!("LOC {:+.0}", current.code_lines as f32 - previous.code_lines as f32),
                    MUTED,
                );
                trend_badge(ui, "complexity", current.average_complexity - previous.average_complexity, true);
                trend_badge(ui, "readability", current.average_readability - previous.average_readability, false);
                trend_badge(ui, "duplication", current.duplication_percent - previous.duplication_percent, true);
            });
        }

        ui.add_space(18.0);
        ui.columns(2, |columns| {
            widgets::section_title(&mut columns[0], "Change pulse");
            egui::Frame::group(columns[0].style()).show(&mut columns[0], |ui| {
                ui.set_min_height(190.0);
                if snapshot.git.available {
                    ui.horizontal(|ui| {
                        ui.label("Branch");
                        ui.label(RichText::new(snapshot.git.branch.as_deref().unwrap_or("detached")).monospace().strong());
                    });
                    ui.horizontal(|ui| {
                        ui.label("Working tree");
                        let (text, color) = if snapshot.git.dirty { ("changed", WARNING) } else { ("clean", GOOD) };
                        ui.label(RichText::new(text).strong().color(color));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Changed files");
                        ui.label(snapshot.git.changes.len().to_string());
                    });
                    ui.horizontal(|ui| {
                        ui.label("Affected APIs");
                        ui.label(snapshot.affected.public_apis.len().to_string());
                    });
                    ui.horizontal(|ui| {
                        ui.label("Affected tests");
                        ui.label(snapshot.affected.tests.len().to_string());
                    });
                    ui.horizontal(|ui| {
                        ui.label("Validation commands");
                        let passed = snapshot.validation_runs.iter().filter(|run| {
                            run.status == observatory_domain::ValidationStatus::Passed
                        }).count();
                        ui.label(format!("{passed}/{} passed", snapshot.validation_runs.len()));
                    });
                    ui.add_space(8.0);
                    if ui.button("Inspect impact").clicked() {
                        self.current_view = super::View::Impact;
                    }
                } else {
                    ui.label(RichText::new("This project is not inside a readable Git repository.").color(MUTED));
                }
            });

            widgets::section_title(&mut columns[1], "Risk posture");
            egui::Frame::group(columns[1].style()).show(&mut columns[1], |ui| {
                ui.set_min_height(190.0);
                let critical = snapshot.alerts.iter().filter(|alert| alert.severity == Severity::Critical).count();
                let errors = snapshot.alerts.iter().filter(|alert| alert.severity == Severity::Error).count();
                let warnings = snapshot.alerts.iter().filter(|alert| alert.severity == Severity::Warning).count();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{critical}")).size(28.0).strong().color(DANGER));
                    ui.label("critical");
                    ui.separator();
                    ui.label(RichText::new(format!("{errors}")).size(28.0).strong().color(DANGER));
                    ui.label("errors");
                    ui.separator();
                    ui.label(RichText::new(format!("{warnings}")).size(28.0).strong().color(WARNING));
                    ui.label("warnings");
                });
                ui.add_space(12.0);
                for alert in snapshot.alerts.iter().take(3) {
                    ui.horizontal(|ui| {
                        widgets::severity_badge(ui, alert.severity);
                        ui.label(&alert.title);
                    });
                }
                if snapshot.alerts.is_empty() {
                    ui.label(RichText::new("No active guardrail violations.").color(GOOD));
                }
                ui.add_space(8.0);
                if ui.button("Open review queue").clicked() {
                    self.current_view = super::View::Review;
                }
            });
        });

        ui.add_space(18.0);
        widgets::section_title(ui, "Repository composition");
        egui::Grid::new("composition_grid").num_columns(4).spacing([22.0, 10.0]).show(ui, |ui| {
            label_value(ui, "Files", snapshot.metrics.file_count);
            label_value(ui, "Parsed source", snapshot.metrics.parsed_file_count);
            label_value(ui, "Public APIs", snapshot.metrics.public_symbol_count);
            label_value(ui, "Tests", snapshot.metrics.test_count);
            ui.end_row();
            label_value(ui, "Average file", snapshot.metrics.average_file_lines.round() as usize);
            label_value(ui, "Average function", snapshot.metrics.average_function_lines.round() as usize);
            label_value(ui, "Maximum complexity", snapshot.metrics.maximum_complexity);
            label_value(ui, "Temporal couplings", snapshot.temporal_coupling.len());
            ui.end_row();
        });
    }
}

fn trend_badge(ui: &mut egui::Ui, label: &str, delta: f32, lower_is_better: bool) {
    let favorable = if lower_is_better { delta <= 0.0 } else { delta >= 0.0 };
    let color = if delta.abs() < f32::EPSILON {
        MUTED
    } else if favorable {
        GOOD
    } else {
        DANGER
    };
    widgets::badge(ui, &format!("{label} {delta:+.1}"), color);
}

fn label_value(ui: &mut egui::Ui, label: &str, value: usize) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).small().color(MUTED));
        ui.label(RichText::new(format_number(value)).size(18.0).strong());
    });
}

fn format_number(value: usize) -> String {
    let text = value.to_string();
    let mut output = String::with_capacity(text.len() + text.len() / 3);
    for (index, character) in text.chars().enumerate() {
        if index > 0 && (text.len() - index) % 3 == 0 {
            output.push(',');
        }
        output.push(character);
    }
    output
}
