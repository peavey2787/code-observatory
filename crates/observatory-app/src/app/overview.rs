use eframe::egui::{self, RichText};
use observatory_domain::{ProjectSnapshot, Severity};

use super::ObservatoryApp;
use crate::{
    theme::{DANGER, GOOD, MUTED, PANEL_ALT, WARNING},
    widgets,
};

impl ObservatoryApp {
    pub(crate) fn overview_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(
            ui,
            "System overview",
            "A live, repository-wide view of structure, quality, risk, and change.",
        );
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            ui.label("Building the first snapshot…");
            return;
        };

        ui.horizontal_wrapped(|ui| {
            widgets::metric_card(
                ui,
                "Code",
                format_number(snapshot.metrics.code_lines),
                "logical source lines",
            );
            widgets::metric_card(
                ui,
                "Symbols",
                format_number(snapshot.metrics.symbol_count),
                "definitions indexed",
            );
            widgets::metric_card(
                ui,
                "Complexity",
                format!("{:.1}", snapshot.metrics.average_complexity),
                "average per function",
            );
            widgets::metric_card(
                ui,
                "Readability",
                format!("{:.0}", snapshot.metrics.average_readability),
                "heuristic score / 100",
            );
            widgets::metric_card(
                ui,
                "Duplication",
                format!("{:.1}%", snapshot.metrics.duplication_percent),
                "intra/cross-file shingles",
            );
            widgets::metric_card(
                ui,
                "Coverage",
                snapshot
                    .coverage
                    .percent
                    .map_or_else(|| "—".to_owned(), |value| format!("{value:.1}%")),
                if snapshot.coverage.available {
                    "imported from LCOV"
                } else {
                    "no LCOV report found"
                },
            );
        });

        if snapshot.trends.len() >= 2 {
            let previous = &snapshot.trends[snapshot.trends.len() - 2].metrics;
            let current = &snapshot.metrics;
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Since the prior distinct snapshot").color(MUTED));
                widgets::badge(
                    ui,
                    &format!(
                        "LOC {:+.0}",
                        current.code_lines as f32 - previous.code_lines as f32
                    ),
                    MUTED,
                );
                trend_badge(
                    ui,
                    "complexity",
                    current.average_complexity - previous.average_complexity,
                    true,
                );
                trend_badge(
                    ui,
                    "readability",
                    current.average_readability - previous.average_readability,
                    false,
                );
                trend_badge(
                    ui,
                    "duplication",
                    current.duplication_percent - previous.duplication_percent,
                    true,
                );
            });
        }

        ui.add_space(18.0);
        if ui.available_width() >= 760.0 {
            ui.columns(2, |columns| {
                change_pulse_panel(&mut columns[0], &snapshot, self);
                risk_posture_panel(&mut columns[1], &snapshot, self);
            });
        } else {
            change_pulse_panel(ui, &snapshot, self);
            ui.add_space(14.0);
            risk_posture_panel(ui, &snapshot, self);
        }

        ui.add_space(18.0);
        widgets::section_title(ui, "Repository composition");
        ui.horizontal_wrapped(|ui| {
            composition_card(ui, "Files", snapshot.metrics.file_count);
            composition_card(ui, "Parsed source", snapshot.metrics.parsed_file_count);
            composition_card(ui, "Public APIs", snapshot.metrics.public_symbol_count);
            composition_card(ui, "Tests", snapshot.metrics.test_count);
            composition_card(
                ui,
                "Average file",
                snapshot.metrics.average_file_lines.round() as usize,
            );
            composition_card(
                ui,
                "Average function",
                snapshot.metrics.average_function_lines.round() as usize,
            );
            composition_card(
                ui,
                "Maximum complexity",
                snapshot.metrics.maximum_complexity,
            );
            composition_card(
                ui,
                "Temporal couplings",
                snapshot.temporal_coupling.len(),
            );
        });
    }
}

fn change_pulse_panel(
    ui: &mut egui::Ui,
    snapshot: &ProjectSnapshot,
    app: &mut ObservatoryApp,
) {
    widgets::section_title(ui, "Change pulse");
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_height(190.0);
        if snapshot.git.available {
            key_value(
                ui,
                "Branch",
                snapshot.git.branch.as_deref().unwrap_or("detached"),
                true,
            );
            let (tree, color) = if snapshot.git.dirty {
                ("changed", WARNING)
            } else {
                ("clean", GOOD)
            };
            ui.horizontal_wrapped(|ui| {
                ui.label("Working tree");
                ui.label(RichText::new(tree).strong().color(color));
            });
            key_value(ui, "Changed files", &snapshot.git.changes.len().to_string(), false);
            key_value(
                ui,
                "Affected APIs",
                &snapshot.affected.public_apis.len().to_string(),
                false,
            );
            key_value(
                ui,
                "Affected tests",
                &snapshot.affected.tests.len().to_string(),
                false,
            );
            let passed = snapshot
                .validation_runs
                .iter()
                .filter(|run| run.status == observatory_domain::ValidationStatus::Passed)
                .count();
            key_value(
                ui,
                "Validation commands",
                &format!("{passed}/{} passed", snapshot.validation_runs.len()),
                false,
            );
            ui.add_space(8.0);
            if ui.button("Inspect impact").clicked() {
                app.current_view = super::View::Impact;
            }
        } else {
            ui.label(
                RichText::new("This project is not inside a readable Git repository.")
                    .color(MUTED),
            );
        }
    });
}

fn risk_posture_panel(
    ui: &mut egui::Ui,
    snapshot: &ProjectSnapshot,
    app: &mut ObservatoryApp,
) {
    widgets::section_title(ui, "Risk posture");
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_height(190.0);
        let critical = snapshot
            .alerts
            .iter()
            .filter(|alert| alert.severity == Severity::Critical)
            .count();
        let errors = snapshot
            .alerts
            .iter()
            .filter(|alert| alert.severity == Severity::Error)
            .count();
        let warnings = snapshot
            .alerts
            .iter()
            .filter(|alert| alert.severity == Severity::Warning)
            .count();
        ui.horizontal_wrapped(|ui| {
            risk_count(ui, critical, "critical", DANGER);
            risk_count(ui, errors, "errors", DANGER);
            risk_count(ui, warnings, "warnings", WARNING);
        });
        ui.add_space(12.0);
        for alert in snapshot.alerts.iter().take(3) {
            ui.horizontal_wrapped(|ui| {
                widgets::severity_badge(ui, alert.severity);
                ui.label(&alert.title);
            });
        }
        if snapshot.alerts.is_empty() {
            ui.label(RichText::new("No active guardrail violations.").color(GOOD));
        }
        ui.add_space(8.0);
        if ui.button("Open review queue").clicked() {
            app.current_view = super::View::Review;
        }
    });
}

fn key_value(ui: &mut egui::Ui, label: &str, value: &str, monospace: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        if monospace {
            ui.label(RichText::new(value).monospace().strong());
        } else {
            ui.label(RichText::new(value).strong());
        }
    });
}

fn risk_count(ui: &mut egui::Ui, value: usize, label: &str, color: egui::Color32) {
    ui.label(RichText::new(value.to_string()).size(26.0).strong().color(color));
    ui.label(label);
}

fn composition_card(ui: &mut egui::Ui, label: &str, value: usize) {
    egui::Frame::new()
        .fill(PANEL_ALT)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_min_width(150.0);
            ui.label(RichText::new(label).color(MUTED));
            ui.label(RichText::new(format_number(value)).size(21.0).strong());
        });
}

fn trend_badge(ui: &mut egui::Ui, label: &str, delta: f32, lower_is_better: bool) {
    let favorable = if lower_is_better {
        delta <= 0.0
    } else {
        delta >= 0.0
    };
    let color = if delta.abs() < f32::EPSILON {
        MUTED
    } else if favorable {
        GOOD
    } else {
        DANGER
    };
    widgets::badge(ui, &format!("{label} {delta:+.1}"), color);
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
