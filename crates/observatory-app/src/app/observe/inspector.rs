use std::path::Path;

use eframe::egui::{self, RichText};
use observatory_domain::{Confidence, ReferenceEdge};
use observatory_project_state::{ObserveViewKind, ReferenceCorrection};

use super::model::ObserveSelection;
use crate::{
    app::{ObservatoryApp, View},
    theme::{ACCENT, GOOD, MUTED},
    widgets,
};

impl ObservatoryApp {
    pub(super) fn observe_inspector(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        widgets::section_title(ui, "Inspector");
        let Some(selection) = self.observe.selection.clone() else {
            ui.label(RichText::new("Select a node or dependency link.").color(MUTED));
            ui.add_space(10.0);
            ui.label(
                RichText::new(
                    "Files and folders show exact containment. Dependency links display confidence because name-based cross-language resolution can be uncertain.",
                )
                .small()
                .color(MUTED),
            );
            let saved = self.observe.settings.reference_corrections.clone();
            if !saved.is_empty() {
                ui.add_space(12.0);
                egui::CollapsingHeader::new(format!("Saved corrections ({})", saved.len()))
                    .show(ui, |ui| {
                        for correction in saved {
                            ui.horizontal(|ui| {
                                let summary = if correction.suppressed {
                                    "suppressed"
                                } else if correction.target_symbol_id.is_some() {
                                    "retargeted"
                                } else {
                                    "confidence override"
                                };
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {} · {:.0}%",
                                        &correction.edge_id[..correction.edge_id.len().min(8)],
                                        summary,
                                        correction.confidence.score() * 100.0,
                                    ))
                                    .small()
                                    .monospace(),
                                );
                                if ui.small_button("Remove").clicked() {
                                    self.clear_reference_correction(&correction.edge_id);
                                }
                            });
                        }
                    });
            }
            return;
        };
        egui::ScrollArea::vertical().show(ui, |ui| match selection {
            ObserveSelection::Directory(path) => self.directory_inspector(ui, &path),
            ObserveSelection::File(file_id) => self.file_inspector(ui, snapshot, &file_id),
            ObserveSelection::Symbol(symbol_id) => {
                self.symbol_inspector(ui, snapshot, &symbol_id)
            }
            ObserveSelection::Reference(edge_id)
            | ObserveSelection::UnresolvedReference(edge_id) => {
                self.reference_inspector(ui, snapshot, &edge_id)
            }
        });
    }

    fn directory_inspector(&mut self, ui: &mut egui::Ui, path: &Path) {
        ui.label(RichText::new(if path.as_os_str().is_empty() {
            "Project root".to_owned()
        } else {
            path.display().to_string()
        })
        .strong());
        widgets::confidence_badge(ui, Confidence::Exact);
        ui.label(RichText::new("Physical containment from the filesystem.").small().color(MUTED));
        ui.label(
            RichText::new("The topology view is now focused here. Use Up one level to move outward.")
                .small()
                .color(MUTED),
        );
    }

    fn file_inspector(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        file_id: &str,
    ) {
        let Some(file) = snapshot.file(file_id) else {
            ui.label("The selected file is no longer present.");
            return;
        };
        self.selected_file = Some(file.id.clone());
        ui.label(RichText::new(file.relative_path.display().to_string()).strong());
        ui.label(RichText::new(file.language.display_name()).color(MUTED));
        ui.horizontal_wrapped(|ui| {
            widgets::badge(ui, &format!("{} lines", file.total_lines), ACCENT);
            widgets::badge(ui, &format!("{} functions", file.function_count), ACCENT);
            widgets::badge(ui, &format!("complexity {}", file.complexity), ACCENT);
        });
        ui.add_space(8.0);
        if ui.button("Show symbols in this file").clicked() {
            self.observe.set_view(ObserveViewKind::Symbols);
            self.persist_observe_settings(false);
        }
        if ui.button("Show dependency neighborhood").clicked() {
            self.observe.set_view(ObserveViewKind::Dependencies);
            self.persist_observe_settings(false);
        }
        if ui.button("Edit safely").clicked() {
            self.load_editor(&file.relative_path);
            self.current_view = View::Editor;
        }
    }

    fn symbol_inspector(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        symbol_id: &str,
    ) {
        let Some(symbol) = snapshot.symbols.iter().find(|symbol| symbol.id == symbol_id) else {
            ui.label("The selected symbol is no longer present.");
            return;
        };
        self.selected_symbol = Some(symbol.id.clone());
        self.selected_file = Some(symbol.file_id.clone());
        ui.label(RichText::new(&symbol.name).size(18.0).strong());
        ui.label(RichText::new(format!("{:?} · {:?}", symbol.kind, symbol.visibility)).color(MUTED));
        ui.label(RichText::new(&symbol.signature).monospace());
        ui.label(format!(
            "Lines {}–{} · complexity {}",
            symbol.range.start_line, symbol.range.end_line, symbol.complexity
        ));
        widgets::confidence_badge(ui, Confidence::Exact);
        ui.label(
            RichText::new("Definition and containment come directly from the Tree-sitter syntax tree.")
                .small()
                .color(MUTED),
        );
        let incoming = snapshot
            .references
            .iter()
            .filter(|edge| edge.target_symbol.as_deref() == Some(symbol.id.as_str()))
            .count();
        let outgoing = snapshot
            .references
            .iter()
            .filter(|edge| edge.source_symbol.as_deref() == Some(symbol.id.as_str()))
            .count();
        ui.label(format!("{incoming} incoming · {outgoing} outgoing references"));
        if let Some(file) = snapshot.file(&symbol.file_id) {
            if ui.button("Edit containing file safely").clicked() {
                self.load_editor(&file.relative_path);
                self.current_view = View::Editor;
            }
        }
    }

    fn reference_inspector(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        edge_id: &str,
    ) {
        let Some(edge) = snapshot.references.iter().find(|edge| edge.id == edge_id) else {
            ui.label("This link is suppressed or no longer exists in the latest snapshot.");
            if ui.button("Clear saved correction").clicked() {
                self.clear_reference_correction(edge_id);
            }
            return;
        };
        let source = snapshot.file(&edge.source_file);
        let target = edge.target_file.as_deref().and_then(|id| snapshot.file(id));
        ui.label(RichText::new(&edge.referenced_name).size(18.0).strong());
        ui.label(RichText::new(format!("{:?} at line {}", edge.kind, edge.line)).color(MUTED));
        widgets::confidence_badge(ui, edge.confidence);
        ui.label(format!("Confidence score: {:.0}%", edge.confidence.score() * 100.0));
        if let Some(source) = source {
            ui.label(format!("From: {}", source.relative_path.display()));
        }
        ui.label(match target {
            Some(target) => format!("To: {}", target.relative_path.display()),
            None => "To: unresolved".to_owned(),
        });
        ui.add_space(10.0);
        widgets::section_title(ui, "Correct this link");
        ui.label(
            RichText::new(
                "Corrections are saved only for this project and are applied before impact analysis.",
            )
            .small()
            .color(MUTED),
        );
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt(("reference-confidence", &edge.id))
                .selected_text(self.observe.correction_confidence.label())
                .show_ui(ui, |ui| {
                    for confidence in [
                        Confidence::Low,
                        Confidence::Medium,
                        Confidence::High,
                        Confidence::Exact,
                    ] {
                        ui.selectable_value(
                            &mut self.observe.correction_confidence,
                            confidence,
                            format!("{} ({:.0}%)", confidence.label(), confidence.score() * 100.0),
                        );
                    }
                });
            if ui.button("Apply confidence").clicked() {
                self.upsert_reference_correction(
                    edge,
                    edge.target_symbol.clone(),
                    self.observe.correction_confidence,
                    false,
                );
            }
            if ui.button("Mark incorrect").clicked() {
                self.upsert_reference_correction(edge, None, Confidence::Low, true);
            }
            if ui.button("Clear correction").clicked() {
                self.clear_reference_correction(&edge.id);
            }
        });
        ui.add_space(8.0);
        ui.label("Retarget to a symbol");
        ui.add(
            egui::TextEdit::singleline(&mut self.observe.correction_search)
                .hint_text("type symbol or file name…"),
        );
        let query = self.observe.correction_search.trim().to_ascii_lowercase();
        if !query.is_empty() {
            for symbol in snapshot
                .symbols
                .iter()
                .filter(|symbol| {
                    symbol.name.to_ascii_lowercase().contains(&query)
                        || snapshot.file(&symbol.file_id).is_some_and(|file| {
                            file.relative_path
                                .to_string_lossy()
                                .to_ascii_lowercase()
                                .contains(&query)
                        })
                })
                .take(12)
            {
                let file = snapshot
                    .file(&symbol.file_id)
                    .map(|file| file.relative_path.display().to_string())
                    .unwrap_or_else(|| "unknown file".to_owned());
                if ui
                    .small_button(format!("{} — {}", symbol.name, file))
                    .clicked()
                {
                    self.upsert_reference_correction(
                        edge,
                        Some(symbol.id.clone()),
                        Confidence::Exact,
                        false,
                    );
                }
            }
        }
        if let Some(correction) = self
            .observe
            .settings
            .reference_corrections
            .iter()
            .find(|correction| correction.edge_id == edge.id)
        {
            ui.add_space(8.0);
            widgets::badge(ui, "user corrected", GOOD);
            ui.label(
                RichText::new(if correction.suppressed {
                    "This inferred link is suppressed."
                } else if correction.target_symbol_id.is_some() {
                    "This link is retargeted to a user-selected symbol."
                } else {
                    "The user overrode the confidence level."
                })
                .small()
                .color(MUTED),
            );
        }
    }

    fn upsert_reference_correction(
        &mut self,
        edge: &ReferenceEdge,
        target_symbol_id: Option<String>,
        confidence: Confidence,
        suppressed: bool,
    ) {
        let correction = ReferenceCorrection {
            edge_id: edge.id.clone(),
            target_symbol_id,
            confidence,
            suppressed,
            note: "User correction from Observe".to_owned(),
        };
        if let Some(existing) = self
            .observe
            .settings
            .reference_corrections
            .iter_mut()
            .find(|existing| existing.edge_id == edge.id)
        {
            *existing = correction;
        } else {
            self.observe.settings.reference_corrections.push(correction);
        }
        self.persist_observe_settings(true);
    }

    fn clear_reference_correction(&mut self, edge_id: &str) {
        self.observe
            .settings
            .reference_corrections
            .retain(|correction| correction.edge_id != edge_id);
        self.persist_observe_settings(true);
    }
}
