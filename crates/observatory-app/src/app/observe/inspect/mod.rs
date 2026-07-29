mod metrics;
mod settings;
mod summary;

use eframe::egui::{self, RichText};
use observatory_domain::{PresentationLevel, ProjectSnapshot, metric_definitions};

use crate::{
    app::ObservatoryApp,
    theme::MUTED,
};

pub(super) fn show(
    app: &mut ObservatoryApp,
    context: &egui::Context,
    snapshot: &ProjectSnapshot,
) {
    let Some(scope) = app.observe.pending_inspect.clone() else {
        return;
    };
    let definitions = metric_definitions();
    let (report, plan) = app.cached_audit(snapshot, scope.clone());
    let mut open = true;
    let mut preferences = app.observe.settings.audit.clone();
    let title = format!("Inspect · {}", scope.label());
    egui::Window::new(title)
        .id(egui::Id::new("observe-layered-inspect"))
        .open(&mut open)
        .default_size([920.0, 760.0])
        .min_size([620.0, 480.0])
        .resizable(true)
        .show(context, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("observe-inspect-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.heading(scope.label());
                    ui.label(
                        RichText::new(
                            "Start with the clean summary. Expand deeper layers only when you need their additional detail and evidence.",
                        )
                        .color(MUTED),
                    );
                    ui.add_space(8.0);
                    egui::CollapsingHeader::new("1 · Summary and priority")
                        .default_open(true)
                        .show(ui, |ui| {
                            summary::show(ui, report.as_ref());
                            egui::CollapsingHeader::new("Executive synthesis details")
                                .default_open(false)
                                .show(ui, |ui| {
                                    metrics::show_level(
                                        ui,
                                        PresentationLevel::Summary,
                                        &definitions,
                                        report.as_ref(),
                                    );
                                });
                        });
                    layered_metrics(ui, &definitions, report.as_ref());
                    egui::CollapsingHeader::new("5 · Evidence and metric configuration")
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Execution plan: {} enabled metrics across {} stages · {} require external, dynamic, formal, attested, or manual evidence.",
                                    plan.enabled_metric_count,
                                    plan.stages.len(),
                                    plan.evidence_dependent_metric_count,
                                ))
                                .color(MUTED),
                            );
                            for stage in &plan.stages {
                                ui.label(
                                    RichText::new(format!(
                                        "• {} · {} · {} metrics",
                                        stage.tier.label(),
                                        stage.evidence_kind.label(),
                                        stage.metric_ids.len(),
                                    ))
                                    .small()
                                    .color(MUTED),
                                );
                            }
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "Configure any metric, including its enablement, health weight, and score thresholds.",
                                )
                                .color(MUTED),
                            );
                            if settings::show(
                                ui,
                                &mut preferences,
                                &definitions,
                                &mut app.observe.inspect_metric_search,
                            ) {
                                app.observe.settings.audit = preferences.clone();
                                app.observe.inspect_cache = None;
                                app.observe.settings_dirty = true;
                            }
                        });
                });
        });
    if !open {
        app.observe.pending_inspect = None;
    }
}

fn layered_metrics(
    ui: &mut egui::Ui,
    definitions: &[observatory_domain::MetricDefinition],
    report: &observatory_domain::AuditReport,
) {
    for (number, level) in [
        (2, PresentationLevel::Core),
        (3, PresentationLevel::Deep),
        (4, PresentationLevel::Assurance),
    ] {
        egui::CollapsingHeader::new(format!(
            "{number} · {}",
            level.label()
        ))
        .default_open(level == PresentationLevel::Core)
        .show(ui, |ui| {
            ui.label(RichText::new(level.description()).small().color(MUTED));
            metrics::show_level(ui, level, definitions, report);
        });
    }
}
