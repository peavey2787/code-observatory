use eframe::egui::{self, RichText};

use super::ObservatoryApp;
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn diff_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(ui, "Git diff", "Review the exact working-tree patch while the impact model tracks what it can affect.");
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };
        if !snapshot.git.available {
            widgets::empty_state(ui, "Git is unavailable", "Open a project inside a Git repository to review diffs and temporal coupling.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for change in &snapshot.git.changes {
                widgets::badge(
                    ui,
                    &format!("{:?} {} +{} −{}", change.kind, change.path.display(), change.additions, change.deletions),
                    crate::theme::ACCENT,
                );
            }
        });
        ui.add_space(10.0);
        if snapshot.git.diff.is_empty() {
            ui.label(RichText::new("No tracked diff. Untracked files may still be listed above.").color(MUTED));
            return;
        }
        let mut diff_text = snapshot.git.diff.clone();
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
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
