use eframe::egui::{self, Align, Layout, RichText};
use observatory_domain::AgentAccessMode;

use crate::theme::{ACCENT, DANGER, GOOD, MUTED, PANEL};

use super::{ObservatoryApp, View};

impl ObservatoryApp {
    pub(super) fn top_bar(&mut self, context: &egui::Context) {
        egui::TopBottomPanel::top("top_bar")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(14, 9)))
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("CODE OBSERVATORY").strong().color(ACCENT));
                    ui.separator();
                    if let Some(root) = &self.root {
                        ui.label(RichText::new(root.display().to_string()).monospace().color(MUTED));
                    } else {
                        ui.label(RichText::new("No project open").color(MUTED));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Open project").clicked() {
                            self.choose_project();
                        }
                        if ui
                            .add_enabled(
                                self.engine.is_some() && !self.scanning,
                                egui::Button::new("Review now"),
                            )
                            .clicked()
                        {
                            self.request_scan();
                        }
                        if self.scanning {
                            ui.spinner();
                        } else {
                            ui.label(RichText::new("● live").color(GOOD));
                        }
                    });
                });
            });
    }

    pub(super) fn navigation(&mut self, context: &egui::Context) {
        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(184.0)
            .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(10, 12)))
            .show(context, |ui| {
                ui.label(RichText::new("OBSERVE").small().strong().color(MUTED));
                ui.add_space(6.0);
                for view in View::ALL {
                    let selected = self.current_view == view;
                    let label = format!("{}  {}", view.glyph(), view.label());
                    if ui.selectable_label(selected, label).clicked() {
                        self.current_view = view;
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    let access = self
                        .access
                        .as_ref()
                        .map_or(AgentAccessMode::ObserveOnly, |state| state.mode);
                    let color = match access {
                        AgentAccessMode::ObserveOnly => ACCENT,
                        AgentAccessMode::Cooperative => GOOD,
                        AgentAccessMode::Locked => DANGER,
                    };
                    ui.label(RichText::new(access.label()).small().strong().color(color));
                    ui.label(RichText::new("Agent gate").small().color(MUTED));
                });
            });
    }

    pub(super) fn status_bar(&self, context: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(12, 6)))
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).small().color(MUTED));
                    if let Some(snapshot) = self.current_snapshot() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} alerts", snapshot.alerts.len()))
                                    .small()
                                    .color(MUTED),
                            );
                            ui.separator();
                            ui.label(
                                RichText::new(format!("{} symbols", snapshot.metrics.symbol_count))
                                    .small()
                                    .color(MUTED),
                            );
                            ui.separator();
                            ui.label(
                                RichText::new(format!("{} LOC", snapshot.metrics.code_lines))
                                    .small()
                                    .color(MUTED),
                            );
                        });
                    }
                });
            });
    }

    pub(super) fn landing(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(110.0);
            ui.label(RichText::new("See the system before changing it.").size(32.0).strong());
            ui.add_space(10.0);
            ui.label(
                RichText::new(
                    "Map structure, symbols, dependencies, history, impact, regressions, and guardrails in one place.",
                )
                .size(16.0)
                .color(MUTED),
            );
            ui.add_space(24.0);
            if ui
                .add_sized([170.0, 42.0], egui::Button::new("Open a codebase"))
                .clicked()
            {
                self.choose_project();
            }
            ui.add_space(12.0);
            ui.label(
                RichText::new(
                    "Project files remain untouched until you explicitly save in the editor.",
                )
                .small()
                .color(MUTED),
            );
        });
    }
}
