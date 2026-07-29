use eframe::egui::{self, RichText};
use observatory_domain::{AuditScope, ProjectSnapshot, Severity};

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

        let (audit, _plan) = self.cached_audit(&snapshot, AuditScope::Repository);
        let tier_score = |index: usize| {
            audit
                .health
                .tier_scores
                .get(index)
                .and_then(|tier| tier.score)
                .map_or_else(|| "—".to_owned(), |score| format!("{score:.1}%"))
        };
        let audit_cards = [
            (
                "Health",
                audit
                    .health
                    .score
                    .map_or_else(|| "—".to_owned(), |score| format!("{score:.1}%")),
                "coverage-aware composite",
            ),
            (
                "Analysis coverage",
                format!("{:.1}%", audit.health.coverage_percent),
                audit.health.confidence.label(),
            ),
            ("Tier 1", tier_score(0), "fast execution"),
            ("Tier 2", tier_score(1), "deep analysis"),
            ("Tier 3", tier_score(2), "high assurance"),
            (
                "Audit profile",
                self.observe.settings.audit.profile.label().to_owned(),
                "configurable metric registry",
            ),
        ];
        widgets::responsive_grid(ui, 180.0, 4, &audit_cards, |ui, card| {
            widgets::metric_card(ui, card.0, &card.1, card.2);
        });
        ui.add_space(8.0);
        if ui.button("Inspect repository metrics").clicked() {
            self.observe.pending_inspect = Some(AuditScope::Repository);
            self.current_view = super::View::Observe;
        }
        ui.add_space(12.0);

        let summary_cards = [
            ("Code", format_number(snapshot.metrics.code_lines), "logical source lines"),
            (
                "Symbols",
                format_number(snapshot.metrics.symbol_count),
                "definitions indexed",
            ),
            (
                "Complexity",
                format!("{:.1}", snapshot.metrics.average_complexity),
                "average per function",
            ),
            (
                "Readability",
                format!("{:.0}", snapshot.metrics.average_readability),
                "heuristic score / 100",
            ),
            (
                "Duplication",
                format!("{:.1}%", snapshot.metrics.duplication_percent),
                "intra/cross-file shingles",
            ),
            (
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
            ),
        ];
        widgets::responsive_grid(ui, 180.0, 4, &summary_cards, |ui, card| {
            widgets::metric_card(ui, card.0, &card.1, card.2);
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
        let composition = [
            ("Files", snapshot.metrics.file_count),
            ("Parsed source", snapshot.metrics.parsed_file_count),
            ("Public APIs", snapshot.metrics.public_symbol_count),
            ("Tests", snapshot.metrics.test_count),
            (
                "Average file",
                snapshot.metrics.average_file_lines.round() as usize,
            ),
            (
                "Average function",
                snapshot.metrics.average_function_lines.round() as usize,
            ),
            ("Maximum complexity", snapshot.metrics.maximum_complexity),
            ("Temporal couplings", snapshot.temporal_coupling.len()),
        ];
        widgets::responsive_grid(ui, 180.0, 4, &composition, |ui, item| {
            composition_card(ui, item.0, item.1);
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
            ui.set_width(ui.available_width());
            ui.set_min_height(72.0);
            ui.add(egui::Label::new(RichText::new(label).color(MUTED)).wrap());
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
