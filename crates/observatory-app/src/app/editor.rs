use std::{fs, path::{Path, PathBuf}};

use eframe::egui::{self, RichText};
use observatory_guard::{
    hash_file, safe_write, safe_write_observatory_state,
    safe_write_observatory_state_with_lease, safe_write_with_lease,
};

use super::{EditorState, EditorTarget, ObservatoryApp};
use crate::{
    theme::{DANGER, GOOD, MUTED, WARNING},
    widgets,
};

impl ObservatoryApp {
    pub(crate) fn load_editor(&mut self, relative: &Path) {
        let Some(path) = self.absolute_path(relative) else {
            return;
        };
        self.load_editor_target(
            EditorTarget::ProjectFile {
                relative_path: relative.to_path_buf(),
            },
            path,
        );
    }

    pub(crate) fn load_observatory_editor(&mut self, path: PathBuf, label: impl Into<String>) {
        self.load_editor_target(
            EditorTarget::ObservatoryFile {
                absolute_path: path.clone(),
                label: label.into(),
            },
            path,
        );
    }

    fn load_editor_target(&mut self, target: EditorTarget, path: PathBuf) {
        match (fs::read_to_string(&path), hash_file(&path)) {
            (Ok(buffer), Ok(expected_hash)) => {
                self.editor = EditorState {
                    target: Some(target),
                    buffer,
                    expected_hash,
                    dirty: false,
                    message: None,
                };
            }
            (source, hash) => {
                let message = source
                    .err()
                    .map(|error| error.to_string())
                    .or_else(|| hash.err().map(|error| error.to_string()))
                    .unwrap_or_else(|| "unknown editor load error".to_owned());
                self.editor = EditorState {
                    message: Some(message),
                    ..EditorState::default()
                };
            }
        }
    }

    pub(crate) fn editor_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(
            ui,
            "Safe editor",
            concat!(
                "Edits use a project write lease, optimistic hash check, external backup, ",
                "and same-directory replacement."
            ),
        );
        let Some(target) = self.editor.target.clone() else {
            widgets::empty_state(
                ui,
                "No file open",
                "Choose “Edit safely” from Observe or open a policy file from Guardrails.",
            );
            return;
        };
        let Some((path, label, observatory_owned)) = self.editor_target_details(&target) else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(label).monospace().strong());
            let state = if self.editor.dirty {
                ("modified", WARNING)
            } else {
                ("unchanged", GOOD)
            };
            ui.label(RichText::new(state.0).strong().color(state.1));
            if observatory_owned {
                widgets::badge(ui, "project-specific Observatory setting", crate::theme::ACCENT);
            }
            if ui.button("Reload from disk").clicked() {
                if self.editor.dirty {
                    self.editor.message = Some(
                        concat!(
                            "Reload refused while the buffer has unsaved changes. ",
                            "Use Discard and reload."
                        )
                        .to_owned(),
                    );
                } else {
                    self.load_editor_target(target.clone(), path.clone());
                }
            }
            if ui.button("Discard and reload").clicked() {
                self.load_editor_target(target.clone(), path.clone());
            }
            if ui
                .add_enabled(self.editor.dirty, egui::Button::new("Save atomically"))
                .clicked()
            {
                self.save_editor(&path, observatory_owned);
            }
        });
        if let Some(message) = &self.editor.message {
            ui.add_space(6.0);
            ui.label(
                RichText::new(message).color(if message.contains("saved") {
                    GOOD
                } else {
                    DANGER
                }),
            );
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                concat!(
                    "A save aborts rather than overwriting when another process changes ",
                    "the file after it was loaded."
                ),
            )
            .color(MUTED),
        );
        ui.add_space(6.0);
        let viewport_width = ui.available_width().max(1.0);
        let viewport_height = ui.available_height().max(1.0);
        let desired_rows = self.editor.buffer.lines().count().clamp(20, 20_000);
        let response = egui::ScrollArea::both()
            .id_salt("safe-editor-content-scroll")
            .auto_shrink([false, false])
            .max_height(viewport_height)
            .show(ui, |ui| {
                ui.set_min_width(viewport_width);
                ui.add(
                    egui::TextEdit::multiline(&mut self.editor.buffer)
                        .font(egui::TextStyle::Monospace)
                        .code_editor()
                        .lock_focus(true)
                        .desired_rows(desired_rows)
                        .desired_width(f32::INFINITY),
                )
            })
            .inner;
        if response.changed() {
            self.editor.dirty = true;
            self.editor.message = None;
        }
    }

    fn editor_target_details(&self, target: &EditorTarget) -> Option<(PathBuf, String, bool)> {
        match target {
            EditorTarget::ProjectFile { relative_path } => Some((
                self.absolute_path(relative_path)?,
                relative_path.display().to_string(),
                false,
            )),
            EditorTarget::ObservatoryFile {
                absolute_path,
                label,
            } => Some((absolute_path.clone(), label.clone(), true)),
        }
    }

    fn save_editor(&mut self, path: &Path, observatory_owned: bool) {
        let Some(config) = self.config.as_ref() else {
            return;
        };
        let Some(root) = self.root.as_ref() else {
            return;
        };
        let result = match (observatory_owned, self.exclusive_lease.as_ref()) {
            (true, Some(lease)) => safe_write_observatory_state_with_lease(
                root,
                path,
                &self.editor.expected_hash,
                self.editor.buffer.as_bytes(),
                config.advanced.backup_generations,
                lease,
            ),
            (true, None) => safe_write_observatory_state(
                root,
                path,
                &self.editor.expected_hash,
                self.editor.buffer.as_bytes(),
                config.advanced.backup_generations,
            ),
            (false, Some(lease)) => safe_write_with_lease(
                root,
                path,
                &self.editor.expected_hash,
                self.editor.buffer.as_bytes(),
                config.advanced.backup_generations,
                lease,
            ),
            (false, None) => safe_write(
                root,
                path,
                &self.editor.expected_hash,
                self.editor.buffer.as_bytes(),
                config.advanced.backup_generations,
            ),
        };
        match result {
            Ok(receipt) => {
                self.editor.expected_hash = receipt.new_hash;
                self.editor.dirty = false;
                self.editor.message = Some(format!(
                    "Safely saved. Backup: {}",
                    receipt.backup.as_ref().map_or_else(
                        || "not needed".to_owned(),
                        |path| path.display().to_string(),
                    )
                ));
                self.status = format!("Saved {}", receipt.path.display());
                if observatory_owned {
                    self.reload_config();
                } else {
                    self.request_scan();
                }
            }
            Err(error) => {
                self.editor.message = Some(format!("Save aborted: {error}"));
                self.status = "Save aborted; the buffer was preserved".to_owned();
            }
        }
    }
}
