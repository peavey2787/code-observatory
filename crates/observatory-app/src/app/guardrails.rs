use eframe::egui::{self, RichText};
use observatory_config::{advanced_config_path, basic_config_path, serialize_basic_config};
use observatory_domain::AgentAccessMode;
use observatory_guard::{
    capture_structure_baselines, safe_write_observatory_state,
    safe_write_observatory_state_with_lease,
};

use super::{ObservatoryApp, View};
use crate::{
    theme::{ACCENT, DANGER, GOOD, MUTED},
    widgets,
};

impl ObservatoryApp {
    pub(crate) fn guardrails_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(
            ui,
            "Guardrails and locks",
            concat!(
                "Keep common choices simple, while advanced policy remains available ",
                "in one separate file."
            ),
        );
        let Some(root) = self.root.clone() else {
            return;
        };

        widgets::section_title(ui, "Review cadence");
        let mut changed = false;
        if let Some(config) = self.config.as_mut() {
            changed |= ui
                .checkbox(
                    &mut config.basic.automatic_review,
                    "Automatically review filesystem changes and reconcile periodically",
                )
                .changed();
            let pending_change =
                config.basic.automatic_review != self.automatic_review_enabled;
            let cadence_message = if pending_change {
                "Save basic settings to apply this review-cadence change."
            } else if config.basic.automatic_review {
                "Live review is enabled. The Live indicator remains visible while a scan runs."
            } else {
                "Automatic review is off. Use Review now in the top bar for a fresh snapshot."
            };
            ui.label(RichText::new(cadence_message).color(MUTED));
        } else {
            ui.spinner();
            return;
        }

        ui.add_space(18.0);
        widgets::section_title(ui, "AI-agent access");
        ui.label(
            RichText::new(
                concat!(
                    "The gate coordinates agents that use the included wrapper or lease protocol. ",
                    "It is not an operating-system sandbox."
                ),
            )
            .color(MUTED),
        );
        ui.add_space(8.0);
        let current_mode = self
            .access
            .as_ref()
            .map_or(AgentAccessMode::ObserveOnly, |state| state.mode);
        let access_modes = [
            (
                AgentAccessMode::ObserveOnly,
                "Observe only",
                "Inspection is allowed. Agent writes are denied.",
                ACCENT,
            ),
            (
                AgentAccessMode::Cooperative,
                "Cooperative",
                "Wrapped writers share a lease and integrations should use hash checks.",
                GOOD,
            ),
            (
                AgentAccessMode::Locked,
                "Locked",
                "The observatory holds the lease; wrapped agents are refused.",
                DANGER,
            ),
        ];
        let mut requested_mode = None;
        widgets::responsive_grid(ui, 220.0, 3, &access_modes, |ui, item| {
            if access_card(ui, item.1, item.2, item.3, current_mode == item.0) {
                requested_mode = Some(item.0);
            }
        });
        if let Some(mode) = requested_mode {
            self.set_agent_mode(mode);
        }

        ui.add_space(18.0);
        widgets::section_title(ui, "Basic limits");
        if let Some(config) = self.config.as_mut() {
            changed |= usize_setting(
                ui,
                "Maximum lines per file",
                &mut config.basic.max_file_lines,
                50..=10_000,
                "Refactor pressure, not a language rule",
            );
            changed |= usize_setting(
                ui,
                "Maximum functions per file",
                &mut config.basic.max_functions_per_file,
                1..=500,
                "Counts functions and methods",
            );
            changed |= usize_setting(
                ui,
                "Maximum lines per function",
                &mut config.basic.max_function_lines,
                5..=2_000,
                "Long definitions enter the review queue",
            );
            changed |= usize_setting(
                ui,
                "Maximum complexity",
                &mut config.basic.max_complexity_per_function,
                1..=100,
                "Estimated cyclomatic complexity",
            );
            changed |= u8_setting(
                ui,
                "Minimum readability",
                &mut config.basic.minimum_readability_score,
                "Weighted heuristic score",
            );
            changed |= f32_setting(
                ui,
                "Minimum coverage %",
                &mut config.basic.minimum_coverage_percent,
                "Applied when LCOV exists",
            );
            changed |= f32_setting(
                ui,
                "Maximum duplication %",
                &mut config.basic.maximum_duplication_percent,
                "Cross-file five-line shingles",
            );
        }
        self.guardrails_dirty |= changed;
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.guardrails_dirty,
                    egui::Button::new("Save basic settings"),
                )
                .clicked()
            {
                self.save_basic_settings(&root);
            }
            if ui.button("Reload policies from disk").clicked() {
                self.reload_config();
            }
        });

        ui.add_space(18.0);
        widgets::section_title(ui, "Structure locks");
        let Some(config) = self.config.clone() else {
            return;
        };
        for rule in config.all_structure_locks() {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    widgets::severity_badge(ui, rule.severity);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&rule.name).strong());
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "{:?} · roots: {}",
                                    rule.kind,
                                    rule.roots.join(", ")
                                ))
                                .color(MUTED),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "deny additions: {} · deny removals: {} · lock edges: {}",
                                    rule.deny_new_paths,
                                    rule.deny_removed_paths,
                                    rule.lock_dependency_edges
                                ))
                                .color(MUTED),
                            )
                            .wrap(),
                        );
                    });
                });
            });
            ui.add_space(5.0);
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Capture current structure as baseline").clicked() {
                match self
                    .snapshot
                    .as_ref()
                    .map(|snapshot| capture_structure_baselines(snapshot, &config))
                {
                    Some(Ok(paths)) => {
                        self.status = format!("Captured {} structure baselines", paths.len());
                        self.request_scan();
                    }
                    Some(Err(error)) => {
                        self.status = format!("Could not capture baselines: {error}");
                    }
                    None => self.status = "No snapshot is available yet".to_owned(),
                }
            }
            if ui.button("Edit advanced policy").clicked() {
                match advanced_config_path(&root) {
                    Ok(path) => {
                        self.load_observatory_editor(path, "Advanced policy (project-specific)");
                        self.current_view = View::Editor;
                    }
                    Err(error) => {
                        self.status = format!("Could not locate advanced policy: {error}");
                    }
                }
            }
            if ui.button("Edit basic policy as TOML").clicked() {
                match basic_config_path(&root) {
                    Ok(path) => {
                        self.load_observatory_editor(path, "Basic policy (project-specific)");
                        self.current_view = View::Editor;
                    }
                    Err(error) => {
                        self.status = format!("Could not locate basic policy: {error}");
                    }
                }
            }
        });
    }

    fn save_basic_settings(&mut self, root: &std::path::Path) {
        let Some(config) = self.config.as_ref() else {
            self.status = "Guardrail configuration is unavailable".to_owned();
            return;
        };
        let Some(expected_hash) = self.basic_config_hash.clone() else {
            self.status =
                "Basic policy fingerprint is unavailable; reload policies first".to_owned();
            return;
        };
        let content = match serialize_basic_config(&config.basic) {
            Ok(content) => content,
            Err(error) => {
                self.status = format!("Could not serialize guardrails: {error}");
                return;
            }
        };
        let path = match basic_config_path(root) {
            Ok(path) => path,
            Err(error) => {
                self.status = format!("Could not locate basic policy: {error}");
                return;
            }
        };
        let result = if let Some(lease) = &self.exclusive_lease {
            safe_write_observatory_state_with_lease(
                root,
                &path,
                &expected_hash,
                &content,
                config.advanced.backup_generations,
                lease,
            )
        } else {
            safe_write_observatory_state(
                root,
                &path,
                &expected_hash,
                &content,
                config.advanced.backup_generations,
            )
        };
        match result {
            Ok(receipt) => {
                self.basic_config_hash = Some(receipt.new_hash);
                self.automatic_review_enabled = config.basic.automatic_review;
                self.guardrails_dirty = false;
                self.status = "Basic settings saved safely".to_owned();
                self.request_scan();
            }
            Err(error) => {
                self.status = format!(
                    "Basic settings save aborted; reload policies before retrying: {error}"
                );
            }
        }
    }
}

fn setting_row(
    ui: &mut egui::Ui,
    label: &str,
    detail: &str,
    control: impl FnOnce(&mut egui::Ui) -> bool,
) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(crate::theme::PANEL_ALT)
        .corner_radius(7)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if ui.available_width() < 520.0 {
                ui.add(egui::Label::new(RichText::new(label).strong()).wrap());
                changed = control(ui);
                ui.add(egui::Label::new(RichText::new(detail).color(MUTED)).wrap());
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Label::new(RichText::new(label).strong()).wrap());
                    changed = control(ui);
                    ui.add(egui::Label::new(RichText::new(detail).color(MUTED)).wrap());
                });
            }
        });
    ui.add_space(5.0);
    changed
}

fn usize_setting(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut usize,
    range: std::ops::RangeInclusive<usize>,
    detail: &str,
) -> bool {
    setting_row(ui, label, detail, |ui| {
        ui.add(egui::DragValue::new(value).range(range)).changed()
    })
}

fn u8_setting(ui: &mut egui::Ui, label: &str, value: &mut u8, detail: &str) -> bool {
    setting_row(ui, label, detail, |ui| {
        ui.add(egui::DragValue::new(value).range(0..=100)).changed()
    })
}

fn f32_setting(ui: &mut egui::Ui, label: &str, value: &mut f32, detail: &str) -> bool {
    setting_row(ui, label, detail, |ui| {
        ui.add(egui::DragValue::new(value).range(0.0..=100.0).speed(0.5))
            .changed()
    })
}

fn access_card(
    ui: &mut egui::Ui,
    title: &str,
    detail: &str,
    color: egui::Color32,
    selected: bool,
) -> bool {
    egui::Frame::new()
        .fill(if selected {
            color.gamma_multiply(0.18)
        } else {
            crate::theme::PANEL_ALT
        })
        .stroke(egui::Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            color.gamma_multiply(if selected { 1.0 } else { 0.35 }),
        ))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(92.0);
            ui.add(
                egui::Label::new(RichText::new(title).strong().color(color)).wrap(),
            );
            ui.add(egui::Label::new(RichText::new(detail).color(MUTED)).wrap());
        })
        .response
        .interact(egui::Sense::click())
        .clicked()
}
