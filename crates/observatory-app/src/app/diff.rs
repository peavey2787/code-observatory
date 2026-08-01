use eframe::egui::{self, RichText};

use super::ObservatoryApp;
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn diff_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(
            ui,
            "Git diff",
            "Review the exact working-tree patch while the impact model tracks what it can affect.",
        );
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };
        if !snapshot.git.available {
            widgets::empty_state(
                ui,
                "Git is unavailable",
                "Open a project inside a Git repository to review diffs and temporal coupling.",
            );
            return;
        }
        egui::CollapsingHeader::new(format!(
            "Changed files ({})",
            snapshot.git.changes.len()
        ))
        .default_open(true)
        .show(ui, |ui| {
            for change in &snapshot.git.changes {
                egui::Frame::new()
                    .fill(crate::theme::PANEL_ALT)
                    .corner_radius(6)
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "{:?} {}  +{} −{}",
                                    change.kind,
                                    change.path.display(),
                                    change.additions,
                                    change.deletions
                                ))
                                .monospace(),
                            )
                            .wrap(),
                        );
                    });
                ui.add_space(4.0);
            }
        });
        ui.add_space(10.0);
        if snapshot.git.diff.is_empty() {
            ui.add(
                egui::Label::new(
                    RichText::new("No tracked diff. Untracked files may still be listed above.")
                        .color(MUTED),
                )
                .wrap(),
            );
            return;
        }
        let mut diff_text = snapshot.git.diff.clone();
        let viewer_height = (ui.clip_rect().height() * 0.65).clamp(320.0, 720.0);
        egui::ScrollArea::both()
            .id_salt("git-diff-scroll")
            .auto_shrink([false, false])
            .max_height(viewer_height)
            .show(ui, |ui| {
                ui.set_min_height(viewer_height);
                ui.add(
                    egui::TextEdit::multiline(&mut diff_text)
                        .font(egui::TextStyle::Monospace)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                );
            });
    }
}
