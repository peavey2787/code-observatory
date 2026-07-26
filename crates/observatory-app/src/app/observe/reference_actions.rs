use eframe::egui::{self, RichText};
use observatory_domain::{Confidence, ProjectSnapshot, ReferenceEdge};
use observatory_project_state::ReferenceCorrection;

use crate::{
    app::ObservatoryApp,
    theme::{GOOD, MUTED},
    widgets,
};

impl ObservatoryApp {
    pub(super) fn reference_actions(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &ProjectSnapshot,
        edge_id: &str,
    ) {
        let Some(edge) = snapshot.references.iter().find(|edge| edge.id == edge_id) else {
            ui.label("This link is suppressed or no longer exists in the latest snapshot.");
            if widgets::full_width_button(ui, "Clear saved correction").clicked() {
                self.clear_reference_correction(edge_id);
            }
            return;
        };
        self.selection_heading(
            ui,
            edge.referenced_name.clone(),
            &format!("{:?} at line {}", edge.kind, edge.line),
            edge.confidence,
        );
        ui.label(format!(
            "Confidence score: {:.0}%",
            edge.confidence.score() * 100.0
        ));
        if let Some(source) = snapshot.file(&edge.source_file) {
            ui.add(egui::Label::new(format!("From: {}", source.relative_path.display())).wrap());
        }
        let destination = edge
            .target_file
            .as_deref()
            .and_then(|id| snapshot.file(id))
            .map_or_else(
                || "To: unresolved".to_owned(),
                |target| format!("To: {}", target.relative_path.display()),
            );
        ui.add(egui::Label::new(destination).wrap());
        ui.add_space(10.0);
        self.reference_correction_controls(ui, snapshot, edge);
    }

    fn reference_correction_controls(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &ProjectSnapshot,
        edge: &ReferenceEdge,
    ) {
        widgets::section_title(ui, "Correct this link");
        ui.add(
            egui::Label::new(
                RichText::new(
                    "Corrections are project-specific and are applied before impact analysis.",
                )
                .small()
                .color(MUTED),
            )
            .wrap(),
        );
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
        if widgets::full_width_button(ui, "Apply confidence").clicked() {
            self.upsert_reference_correction(
                edge,
                edge.target_symbol.clone(),
                self.observe.correction_confidence,
                false,
            );
        }
        if widgets::full_width_button(ui, "Mark incorrect").clicked() {
            self.upsert_reference_correction(edge, None, Confidence::Low, true);
        }
        if widgets::full_width_button(ui, "Clear correction").clicked() {
            self.clear_reference_correction(&edge.id);
        }

        ui.add_space(8.0);
        ui.label("Retarget to a symbol");
        ui.add(
            egui::TextEdit::singleline(&mut self.observe.correction_search)
                .hint_text("type symbol or file name…")
                .desired_width(ui.available_width().max(1.0)),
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
                let response = ui.add(
                    egui::Label::new(
                        RichText::new(format!("{} — {}", symbol.name, file)).small(),
                    )
                    .sense(egui::Sense::click())
                    .wrap(),
                );
                if response.clicked() {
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
            let detail = if correction.suppressed {
                "This inferred link is suppressed."
            } else if correction.target_symbol_id.is_some() {
                "This link is retargeted to a user-selected symbol."
            } else {
                "The user overrode the confidence level."
            };
            ui.add(egui::Label::new(RichText::new(detail).small().color(MUTED)).wrap());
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

    pub(super) fn clear_reference_correction(&mut self, edge_id: &str) {
        self.observe
            .settings
            .reference_corrections
            .retain(|correction| correction.edge_id != edge_id);
        self.persist_observe_settings(true);
    }
}
