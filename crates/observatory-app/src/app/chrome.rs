use eframe::egui::{self, RichText};
use observatory_domain::AgentAccessMode;

use crate::theme::{ACCENT, DANGER, GOOD, MUTED, PANEL};

use super::{ObservatoryApp, View};

impl ObservatoryApp {
    pub(super) fn top_bar(&mut self, context: &egui::Context) {
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(context, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .small_button(if self.navigation_open { "Hide menu" } else { "Menu" })
                        .clicked()
                    {
                        self.navigation_open = !self.navigation_open;
                    }
                    ui.label(RichText::new("CODE OBSERVATORY").strong().color(ACCENT));
                    if let Some(root) = &self.root {
                        ui.separator();
                        let full_path = root.display().to_string();
                        let label = if ui.available_width() < 560.0 {
                            root.file_name()
                                .and_then(|name| name.to_str())
                                .unwrap_or(&full_path)
                                .to_owned()
                        } else {
                            full_path.clone()
                        };
                        ui.label(RichText::new(label).monospace().color(MUTED))
                            .on_hover_text(full_path);
                    } else {
                        ui.separator();
                        ui.label(RichText::new("No project open").color(MUTED));
                    }
                    if ui.button("Open project").clicked() {
                        self.open_project_picker(context);
                    }

                    if !self.automatic_review_enabled
                        && ui.button("Review now").clicked()
                        && !self.scanning
                    {
                        self.request_scan();
                    }

                    ui.horizontal(|ui| {
                        if self.engine.is_some() {
                            ui.label(RichText::new("● Live").strong().color(GOOD));
                            if self.scanning {
                                ui.spinner();
                            }
                        } else {
                            ui.label(RichText::new("○ Idle").color(MUTED));
                        }
                    });
                });
            });
    }

    pub(super) fn navigation(&mut self, context: &egui::Context) {
        if !self.navigation_open {
            return;
        }
        egui::SidePanel::left("navigation")
            .resizable(true)
            .default_width(168.0)
            .width_range(132.0..=230.0)
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(10, 12)),
            )
            .show(context, |ui| {
                ui.label(RichText::new("WORKSPACES").strong().color(MUTED));
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .id_salt("navigation-scroll")
                    .max_height((ui.available_height() - 72.0).max(100.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for view in View::ALL {
                            let selected = self.current_view == view;
                            let label = format!("{}  {}", view.glyph(), view.label());
                            if ui.selectable_label(selected, label).clicked() {
                                self.current_view = view;
                            }
                        }
                    });
                ui.separator();
                let access = self
                    .access
                    .as_ref()
                    .map_or(AgentAccessMode::ObserveOnly, |state| state.mode);
                let color = match access {
                    AgentAccessMode::ObserveOnly => ACCENT,
                    AgentAccessMode::Cooperative => GOOD,
                    AgentAccessMode::Locked => DANGER,
                };
                ui.label(RichText::new("Agent gate").color(MUTED));
                ui.label(RichText::new(access.label()).strong().color(color));
            });
    }

    pub(super) fn status_bar(&self, context: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(12, 6)),
            )
            .show(context, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&self.status).color(MUTED));
                    if let Some(snapshot) = self.current_snapshot() {
                        ui.separator();
                        ui.label(
                            RichText::new(format!("{} LOC", snapshot.metrics.code_lines))
                                .color(MUTED),
                        );
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "{} symbols",
                                snapshot.metrics.symbol_count
                            ))
                            .color(MUTED),
                        );
                        ui.separator();
                        ui.label(
                            RichText::new(format!("{} alerts", snapshot.alerts.len()))
                                .color(MUTED),
                        );
                    }
                });
            });
    }

    pub(super) fn landing(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.heading("Open a codebase");
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Choose a project folder to build its structure, symbols, references, changes, and quality model.",
                )
                .color(MUTED),
            );
            ui.add_space(16.0);
            if ui.button("Choose project folder").clicked() {
                self.open_project_picker(ui.ctx());
            }
            if self.project_picker.is_open() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Waiting for the folder browser…").color(MUTED));
                });
            }
        });
    }
}
