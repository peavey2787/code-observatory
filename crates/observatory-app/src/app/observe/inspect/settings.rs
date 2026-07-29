use eframe::egui::{self, RichText};
use observatory_domain::{MetricDefinition, PresentationLevel};
use observatory_project_state::{AuditPreferences, AuditProfile};

use crate::theme::MUTED;

pub(super) fn show(
    ui: &mut egui::Ui,
    preferences: &mut AuditPreferences,
    definitions: &[MetricDefinition],
    search: &mut String,
) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label("Profile");
        egui::ComboBox::from_id_salt("inspect-audit-profile")
            .selected_text(preferences.profile.label())
            .show_ui(ui, |ui| {
                for profile in AuditProfile::ALL {
                    changed |= ui
                        .selectable_value(&mut preferences.profile, profile, profile.label())
                        .changed();
                }
            });
        if ui.button("Reset metric overrides").clicked() {
            preferences.reset_metric_overrides();
            changed = true;
        }
    });
    changed |= ui
        .checkbox(
            &mut preferences.include_heuristics_in_health,
            "Allow heuristic metrics to affect health",
        )
        .changed();
    changed |= ui
        .checkbox(
            &mut preferences.block_on_missing_required_metrics,
            "Treat missing required providers as a quality-gate blocker",
        )
        .changed();
    egui::CollapsingHeader::new("Interactive analysis budget")
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                RichText::new(
                    "Limits source text read synchronously for an Inspect report. Files beyond the budget remain visible as a coverage limitation rather than being treated as analyzed.",
                )
                .small()
                .color(MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label("Maximum source files");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut preferences.interactive_source_file_limit)
                            .range(0..=100_000),
                    )
                    .changed();
                ui.label("Maximum source MiB");
                changed |= ui
                    .add(
                        egui::DragValue::new(
                            &mut preferences.interactive_source_megabyte_limit,
                        )
                        .range(0..=4_096),
                    )
                    .changed();
            });
        });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label("Find metric");
        ui.text_edit_singleline(search);
    });
    ui.label(
        RichText::new(
            "Every taxonomy metric remains visible. Disabling a metric changes its state to Disabled; it is never reported as passing.",
        )
        .small()
        .color(MUTED),
    );
    let query = search.trim().to_ascii_lowercase();
    let visible_definitions = definitions
        .iter()
        .filter(|definition| metric_matches(definition, &query))
        .collect::<Vec<_>>();
    ui.horizontal_wrapped(|ui| {
        if ui.button("Enable visible metrics").clicked() {
            for definition in &visible_definitions {
                preferences.set_metric_enabled(definition.id, true);
            }
            changed = true;
        }
        if ui.button("Disable visible metrics").clicked() {
            for definition in &visible_definitions {
                preferences.set_metric_enabled(definition.id, false);
            }
            changed = true;
        }
        ui.label(
            RichText::new(format!("{} matching metrics", visible_definitions.len()))
                .small()
                .color(MUTED),
        );
    });
    for level in PresentationLevel::ALL {
        let matching = definitions
            .iter()
            .filter(|definition| definition.presentation == level)
            .filter(|definition| metric_matches(definition, &query))
            .collect::<Vec<_>>();
        if matching.is_empty() {
            continue;
        }
        egui::CollapsingHeader::new(format!("{} · {}", level.label(), matching.len()))
            .default_open(level == PresentationLevel::Core)
            .show(ui, |ui| {
                for definition in matching {
                    let mut enabled = preferences.metric_enabled(definition);
                    ui.horizontal_wrapped(|ui| {
                        if ui.checkbox(&mut enabled, definition.name).changed() {
                            preferences.set_metric_enabled(definition.id, enabled);
                            changed = true;
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                definition.tier.label(),
                                definition.maturity.label(),
                            ))
                            .small()
                            .color(MUTED),
                        );
                    });
                    egui::CollapsingHeader::new(format!("Advanced · {}", definition.id))
                        .default_open(false)
                        .show(ui, |ui| {
                            let mut weight = preferences.metric_weight(definition);
                            let (mut warning, mut failure) = preferences.thresholds(definition);
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Health weight");
                                if ui
                                    .add(egui::DragValue::new(&mut weight).range(0.0..=20.0).speed(0.1))
                                    .changed()
                                {
                                    preferences.set_metric_weight(definition.id, weight);
                                    changed = true;
                                }
                                ui.label("Warn below");
                                if ui
                                    .add(egui::DragValue::new(&mut warning).range(0.0..=100.0).suffix("%"))
                                    .changed()
                                {
                                    preferences.set_metric_thresholds(definition.id, warning, failure);
                                    changed = true;
                                }
                                ui.label("Fail below");
                                if ui
                                    .add(egui::DragValue::new(&mut failure).range(0.0..=100.0).suffix("%"))
                                    .changed()
                                {
                                    preferences.set_metric_thresholds(definition.id, warning, failure);
                                    changed = true;
                                }
                            });
                            ui.label(RichText::new(definition.description).small().color(MUTED));
                        });
                    ui.separator();
                }
            });
    }
    changed
}

fn metric_matches(definition: &MetricDefinition, query: &str) -> bool {
    query.is_empty()
        || definition.id.to_ascii_lowercase().contains(query)
        || definition.name.to_ascii_lowercase().contains(query)
        || definition.category.to_ascii_lowercase().contains(query)
        || definition.description.to_ascii_lowercase().contains(query)
}
