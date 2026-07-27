use std::path::Path;

use eframe::egui::{self, RichText};
use observatory_domain::{Confidence, ProjectEntryKind, ProjectSnapshot};

use super::clipboard::ClipboardRequest;
use crate::{
    app::ObservatoryApp,
    theme::{ACCENT, MUTED},
    widgets,
};

impl ObservatoryApp {
    pub(super) fn physical_file_actions(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &ProjectSnapshot,
        path: &Path,
    ) {
        let Some(entry) = snapshot.project_entries.iter().find(|entry| {
            entry.relative_path == path && entry.kind == ProjectEntryKind::File
        }) else {
            ui.label("The selected file is no longer present.");
            return;
        };

        self.selection_heading(
            ui,
            path.display().to_string(),
            "Physical file",
            Confidence::Exact,
        );
        ui.horizontal_wrapped(|ui| {
            widgets::badge(ui, &format!("{} bytes", entry.size_bytes), ACCENT);
            widgets::badge(ui, "not source-indexed", MUTED);
        });
        ui.add(
            egui::Label::new(
                RichText::new(
                    "This file is present in the repository but was excluded from source metrics.",
                )
                .small()
                .color(MUTED),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        widgets::section_title(ui, "File actions");
        if widgets::full_width_button(ui, "Open in editor").clicked() {
            self.open_in_editor(path);
        }
        if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("sh"))
            && widgets::full_width_button(ui, "Run shell script").clicked()
        {
            let result = self.run_shell_script(path);
            self.record_action_result(result, "Shell script opened in a terminal.");
        }
        if widgets::full_width_button(ui, "Copy file contents").clicked() {
            self.start_clipboard_export(ClipboardRequest::FileText(path.to_path_buf()));
        }
        if widgets::full_width_button(ui, "Copy path").clicked() {
            ui.ctx().copy_text(self.display_project_path(path));
            self.observe.action_message = Some("File path copied.".to_owned());
        }
        if widgets::full_width_button(ui, "Reveal in file manager").clicked() {
            let result = self.reveal_project_path(path);
            self.record_action_result(result, "Opened the containing folder.");
        }
        self.file_management(ui, path, false);
    }
}
