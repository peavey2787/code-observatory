use std::{fs, path::Path};

use eframe::egui::{self, RichText};
use observatory_guard::{hash_file, safe_write, safe_write_with_lease};

use super::{EditorState, ObservatoryApp};
use crate::{theme::{DANGER, GOOD, MUTED, WARNING}, widgets};

impl ObservatoryApp {
    pub(crate) fn load_editor(&mut self, relative: &Path) {
        let Some(path) = self.absolute_path(relative) else {
            return;
        };
        match (fs::read_to_string(&path), hash_file(&path)) {
            (Ok(buffer), Ok(expected_hash)) => {
                self.editor = EditorState {
                    relative_path: Some(relative.to_path_buf()),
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
        widgets::page_title(ui, "Safe editor", "Edits use a project write lease, optimistic hash check, backup, and same-directory replacement.");
        let Some(relative) = self.editor.relative_path.clone() else {
            widgets::empty_state(ui, "No file open", "Choose “Edit safely” from the code map or open a policy file from Guardrails.");
            return;
        };
        let Some(path) = self.absolute_path(&relative) else {
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(relative.display().to_string()).monospace().strong());
            let state = if self.editor.dirty { ("modified", WARNING) } else { ("unchanged", GOOD) };
            ui.label(RichText::new(state.0).small().strong().color(state.1));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Reload from disk").clicked() {
                    if self.editor.dirty {
                        self.editor.message = Some("Reload refused while the buffer has unsaved changes. Use Discard and reload.".to_owned());
                    } else {
                        self.load_editor(&relative);
                    }
                }
                if ui.button("Discard and reload").clicked() {
                    self.load_editor(&relative);
                }
                if ui.add_enabled(self.editor.dirty, egui::Button::new("Save atomically")).clicked() {
                    self.save_editor(&path);
                }
            });
        });
        if let Some(message) = &self.editor.message {
            ui.add_space(6.0);
            ui.label(RichText::new(message).color(if message.contains("saved") { GOOD } else { DANGER }));
        }
        ui.add_space(8.0);
        let response = ui.add_sized(
            ui.available_size(),
            egui::TextEdit::multiline(&mut self.editor.buffer)
                .font(egui::TextStyle::Monospace)
                .code_editor()
                .lock_focus(true)
                .desired_width(f32::INFINITY),
        );
        if response.changed() {
            self.editor.dirty = true;
            self.editor.message = None;
        }
        ui.label(RichText::new("A save aborts rather than overwriting when another process changes the file after it was loaded.").small().color(MUTED));
    }

    fn save_editor(&mut self, path: &Path) {
        let Some(config) = self.config.as_ref() else {
            return;
        };
        let Some(root) = self.root.as_ref() else {
            return;
        };
        let result = if let Some(lease) = &self.exclusive_lease {
            safe_write_with_lease(
                root,
                path,
                &self.editor.expected_hash,
                self.editor.buffer.as_bytes(),
                config.advanced.backup_generations,
                lease,
            )
        } else {
            safe_write(
                root,
                path,
                &self.editor.expected_hash,
                self.editor.buffer.as_bytes(),
                config.advanced.backup_generations,
            )
        };
        match result {
            Ok(receipt) => {
                self.editor.expected_hash = receipt.new_hash;
                self.editor.dirty = false;
                self.editor.message = Some(format!(
                    "Safely saved. Backup: {}",
                    receipt.backup.as_ref().map_or_else(|| "not needed".to_owned(), |path| path.display().to_string())
                ));
                self.status = format!("Saved {}", receipt.path.display());
                let saved_policy = matches!(
                    self.editor.relative_path.as_deref(),
                    Some(relative)
                        if relative == Path::new(".observatory/config.toml")
                            || relative == Path::new(".observatory/advanced.toml")
                );
                if saved_policy {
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
