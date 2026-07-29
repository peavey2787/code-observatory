use std::collections::BTreeMap;

use eframe::egui::{self, RichText};
use observatory_domain::{
    AuditReport, MetricDefinition, MetricResult, MetricState, PresentationLevel,
};

use observatory_project_state::AuditPreferences;

use crate::theme::MUTED;
use super::InspectAction;

pub(super) fn show_level(
    ui: &mut egui::Ui,
    level: PresentationLevel,
    definitions: &[MetricDefinition],
    report: &AuditReport,
    preferences: &mut AuditPreferences,
    action: &mut Option<InspectAction>,
) {
    let mut categories = BTreeMap::<&str, Vec<(&MetricDefinition, &MetricResult)>>::new();
    for definition in definitions
        .iter()
        .filter(|definition| definition.presentation == level)
    {
        let Some(result) = report.result(definition.id) else {
            continue;
        };
        categories
            .entry(definition.category)
            .or_default()
            .push((definition, result));
    }
    for (category, metrics) in categories {
        egui::CollapsingHeader::new(format!("{} · {} metrics", category, metrics.len()))
            .default_open(level == PresentationLevel::Core)
            .show(ui, |ui| {
                for (definition, result) in metrics {
                    metric_row(ui, definition, result, preferences, action);
                }
            });
    }
}

fn metric_row(
    ui: &mut egui::Ui,
    definition: &MetricDefinition,
    result: &MetricResult,
    preferences: &mut AuditPreferences,
    action: &mut Option<InspectAction>,
) {
    let value = result
        .value
        .as_ref()
        .map_or_else(|| result.state.label().to_owned(), observatory_domain::MetricValue::display);
    ui.horizontal_wrapped(|ui| {
        let mut enabled = preferences.metric_enabled(definition);
        if ui.checkbox(&mut enabled, "").on_hover_text("Enable or disable this metric").changed() {
            preferences.set_metric_enabled(definition.id, enabled);
        }
        if ui.small_button("Run").on_hover_text("Run only this metric for the inspected scope").clicked() {
            *action = Some(InspectAction::RunMetric(definition.id.to_owned()));
        }
    });
    let title = format!("{} · {} · {}", state_glyph(result.state), definition.name, value);
    egui::CollapsingHeader::new(title)
        .default_open(false)
        .show(ui, |ui| {
            ui.label(&result.explanation);
            ui.add_space(3.0);
            detail(ui, "State", result.state.label());
            detail(ui, "Tier", definition.tier.label());
            detail(ui, "Observed evidence", result.evidence_kind.label());
            detail(ui, "Required evidence", definition.evidence.label());
            detail(ui, "Provider", &result.provider);
            detail(ui, "Confidence", result.confidence.label());
            detail(ui, "Coverage", &format!("{:.1}%", result.coverage_percent));
            detail(ui, "Maturity", definition.maturity.label());
            detail(ui, "Aggregation", &format!("{:?}", definition.aggregation));
            if let Some(score) = result.normalized_score {
                detail(ui, "Normalized score", &format!("{score:.1}%"));
            }
            if !result.limitations.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new("Limitations").strong());
                for limitation in &result.limitations {
                    ui.label(RichText::new(format!("• {limitation}")).small().color(MUTED));
                }
            }
            if !result.findings.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new("Findings").strong());
                for finding in &result.findings {
                    ui.label(format!("• {}", finding.title));
                    ui.label(RichText::new(&finding.explanation).small().color(MUTED));
                }
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("Stable metric ID: {}", definition.id))
                    .small()
                    .color(MUTED),
            );
        });
}

fn detail(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("{label}:")).strong());
        ui.label(value);
    });
}

fn state_glyph(state: MetricState) -> &'static str {
    match state {
        MetricState::Passed => "✓",
        MetricState::Warning => "△",
        MetricState::Failed | MetricState::Error => "✕",
        MetricState::Informational => "•",
        MetricState::Disabled => "○",
        MetricState::NotRun | MetricState::Blocked | MetricState::Stale => "…",
        MetricState::NotApplicable | MetricState::Unsupported => "—",
    }
}

