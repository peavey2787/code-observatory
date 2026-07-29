mod metrics;
mod settings;
mod summary;

use std::sync::Arc;

use eframe::egui::{self, Align, Layout, RichText};
use observatory_analysis::{analyze_scope, plan_analysis};
use observatory_domain::{PresentationLevel, ProjectSnapshot, metric_definitions};
use observatory_project_state::AuditPreferences;

use crate::{app::ObservatoryApp, theme::MUTED};
use super::model::InspectWindow;

#[derive(Debug)]
enum InspectAction {
    RefreshEnabled,
    RunAllIncludingDisabled,
    RunMetric(String),
}

pub(super) fn show(
    app: &mut ObservatoryApp,
    context: &egui::Context,
    snapshot: &ProjectSnapshot,
) {
    app.observe.queue_pending_inspect_window();
    let definitions = metric_definitions();
    let mut windows = std::mem::take(&mut app.observe.inspect_windows);
    let mut retained = Vec::with_capacity(windows.len());

    for mut window in windows.drain(..) {
        let active_preferences = window
            .run_preferences
            .clone()
            .unwrap_or_else(|| app.observe.settings.audit.clone());
        if window.report.is_none() || window.plan.is_none() {
            run_with_preferences(snapshot, &mut window, active_preferences);
        }
        let mut keep_open = true;
        let mut action = None;
        let mut preferences = app.observe.settings.audit.clone();
        let scope = window.scope.clone();
        let title = format!("Inspect · {}", scope.label());
        let viewport_id = egui::ViewportId::from_hash_of(("observe-inspect", window.id));
        let report = Arc::clone(window.report.as_ref().expect("inspect report initialized"));
        let plan = Arc::clone(window.plan.as_ref().expect("inspect plan initialized"));

        context.show_viewport_immediate(
            viewport_id,
            egui::ViewportBuilder::default()
                .with_title(title)
                .with_inner_size([980.0, 820.0])
                .with_min_inner_size([640.0, 480.0]),
            |child_context, _class| {
                egui::CentralPanel::default().show(child_context, |ui| {
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.heading(scope.label());
                        ui.label(
                            RichText::new(
                                "Run the complete scope, refresh enabled metrics, or execute one metric directly. Expand deeper layers only when needed.",
                            )
                            .color(MUTED),
                        );
                        ui.add_space(8.0);
                        run_toolbar(ui, &mut action);
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .id_salt(("observe-inspect-scroll", window.id))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::CollapsingHeader::new("1 · Summary and priority")
                                    .default_open(true)
                                    .show(ui, |ui| {
                                        summary::show(ui, report.as_ref());
                                        egui::CollapsingHeader::new("Executive synthesis details")
                                            .show(ui, |ui| {
                                                metrics::show_level(
                                                    ui,
                                                    PresentationLevel::Summary,
                                                    &definitions,
                                                    report.as_ref(),
                                                    &mut preferences,
                                                    &mut action,
                                                );
                                            });
                                    });
                                layered_metrics(
                                    ui,
                                    &definitions,
                                    report.as_ref(),
                                    &mut preferences,
                                    &mut action,
                                );
                                egui::CollapsingHeader::new("5 · Evidence and metric configuration")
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
                                        if settings::show(
                                            ui,
                                            &mut preferences,
                                            &definitions,
                                            &mut window.metric_search,
                                        ) {
                                            app.observe.settings.audit = preferences.clone();
                                            app.observe.settings_dirty = true;
                                            window.report = None;
                                            window.plan = None;
                                            window.run_preferences = None;
                                        }
                                    });
                            });
                    });
                });
                if child_context.input(|input| input.viewport().close_requested()) {
                    keep_open = false;
                }
            },
        );

        if preferences != app.observe.settings.audit {
            app.observe.settings.audit = preferences;
            app.observe.settings_dirty = true;
            window.report = None;
            window.plan = None;
            window.run_preferences = None;
        }
        if let Some(action) = action {
            apply_action(snapshot, &definitions, &mut window, &app.observe.settings.audit, action);
            context.request_repaint();
        }
        if keep_open {
            retained.push(window);
        }
    }
    app.observe.inspect_windows = retained;
}

fn run_toolbar(ui: &mut egui::Ui, action: &mut Option<InspectAction>) {
    ui.horizontal_wrapped(|ui| {
        if ui.button("Run all tests (including disabled)").clicked() {
            *action = Some(InspectAction::RunAllIncludingDisabled);
        }
        if ui.button("Refresh enabled tests").clicked() {
            *action = Some(InspectAction::RefreshEnabled);
        }
    });
}

fn apply_action(
    snapshot: &ProjectSnapshot,
    definitions: &[observatory_domain::MetricDefinition],
    window: &mut InspectWindow,
    saved_preferences: &AuditPreferences,
    action: InspectAction,
) {
    let preferences = match action {
        InspectAction::RefreshEnabled => saved_preferences.clone(),
        InspectAction::RunAllIncludingDisabled => {
            let mut preferences = saved_preferences.clone();
            for definition in definitions {
                preferences.set_metric_enabled(definition.id, true);
            }
            preferences
        }
        InspectAction::RunMetric(metric_id) => {
            let mut preferences = saved_preferences.clone();
            for definition in definitions {
                preferences.set_metric_enabled(definition.id, definition.id == metric_id);
            }
            preferences
        }
    };
    run_with_preferences(snapshot, window, preferences);
}

fn run_with_preferences(
    snapshot: &ProjectSnapshot,
    window: &mut InspectWindow,
    preferences: AuditPreferences,
) {
    window.report = Some(Arc::new(analyze_scope(
        snapshot,
        window.scope.clone(),
        &preferences,
    )));
    window.plan = Some(Arc::new(plan_analysis(window.scope.kind(), &preferences)));
    window.run_preferences = Some(preferences);
}

fn layered_metrics(
    ui: &mut egui::Ui,
    definitions: &[observatory_domain::MetricDefinition],
    report: &observatory_domain::AuditReport,
    preferences: &mut AuditPreferences,
    action: &mut Option<InspectAction>,
) {
    for (number, level) in [
        (2, PresentationLevel::Core),
        (3, PresentationLevel::Deep),
        (4, PresentationLevel::Assurance),
    ] {
        egui::CollapsingHeader::new(format!("{number} · {}", level.label()))
            .default_open(level == PresentationLevel::Core)
            .show(ui, |ui| {
                ui.label(RichText::new(level.description()).small().color(MUTED));
                metrics::show_level(ui, level, definitions, report, preferences, action);
            });
    }
}
