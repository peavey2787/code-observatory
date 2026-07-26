use std::path::Path;

use eframe::egui::{self, RichText};

use super::{
    file_manager::CreateKind,
    model::ObserveSelection,
};
use crate::{
    app::ObservatoryApp,
    theme::{DANGER, MUTED, WARNING},
};

impl ObservatoryApp {
    pub(super) fn file_management(&mut self, ui: &mut egui::Ui, path: &Path, is_directory: bool) {
        ui.add_space(12.0);
        egui::CollapsingHeader::new("File management")
            .default_open(false)
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Writes require the shared project lease. Existing paths are never overwritten. Delete moves items to external Observatory Trash.",
                        )
                        .small()
                        .color(MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.observe.action_name)
                        .hint_text(if is_directory {
                            "new name, file name, or folder name"
                        } else {
                            "new file name"
                        })
                        .desired_width(ui.available_width().min(280.0)),
                );
                ui.horizontal_wrapped(|ui| {
                    if !path.as_os_str().is_empty() && ui.button("Rename").clicked() {
                        let name = self.observe.action_name.clone();
                        match self.rename_project_path(path, &name) {
                            Ok(new_path) => {
                                self.observe.action_name.clear();
                                self.observe.pending_trash = None;
                                self.observe.selection = if is_directory {
                                    Some(ObserveSelection::Directory(new_path.clone()))
                                } else {
                                    None
                                };
                                self.selected_file = None;
                                self.observe.action_message =
                                    Some(format!("Renamed to {}.", new_path.display()));
                            }
                            Err(error) => self.observe.action_message = Some(error),
                        }
                    }
                    if is_directory && ui.button("New file").clicked() {
                        self.create_from_action_name(path, CreateKind::File);
                    }
                    if is_directory && ui.button("New folder").clicked() {
                        self.create_from_action_name(path, CreateKind::Directory);
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if !path.as_os_str().is_empty() && ui.button("Cut").clicked() {
                        self.observe.cut_path = Some(path.to_path_buf());
                        self.observe.action_message = Some(format!(
                            "Cut staged for {}. Select a destination folder and choose Paste here.",
                            path.display()
                        ));
                    }
                    let paste_requested = is_directory
                        && self.observe.cut_path.is_some()
                        && ui.button("Paste here").clicked();
                    if paste_requested && let Some(source) = self.observe.cut_path.clone() {
                        match self.move_cut_path(&source, path) {
                            Ok(destination) => {
                                self.observe.cut_path = None;
                                self.observe.selection = None;
                                self.selected_file = None;
                                self.observe.action_message =
                                    Some(format!("Moved item to {}.", destination.display()));
                            }
                            Err(error) => self.observe.action_message = Some(error),
                        }
                    }
                    if self.observe.cut_path.is_some() && ui.button("Cancel cut").clicked() {
                        self.observe.cut_path = None;
                        self.observe.action_message = Some("Cut operation cancelled.".to_owned());
                    }
                });
                if let Some(cut) = &self.observe.cut_path {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("Staged: {}", cut.display()))
                                .small()
                                .color(WARNING),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(8.0);
                if !path.as_os_str().is_empty() {
                    if self.observe.pending_trash.as_deref() == Some(path) {
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "Move {} to external Observatory Trash?",
                                    path.display()
                                ))
                                .color(DANGER),
                            )
                            .wrap(),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Confirm move to trash").clicked() {
                                match self.trash_project_path(path) {
                                    Ok(record) => {
                                        self.observe.last_trashed = Some(record);
                                        self.observe.pending_trash = None;
                                        self.observe.selection = None;
                                        self.selected_file = None;
                                        self.observe.action_message = Some(
                                            "Item moved to Observatory Trash. Undo is available below."
                                                .to_owned(),
                                        );
                                    }
                                    Err(error) => self.observe.action_message = Some(error),
                                }
                            }
                            if ui.button("Cancel").clicked() {
                                self.observe.pending_trash = None;
                            }
                        });
                    } else if ui.button("Move to Observatory Trash").clicked() {
                        self.observe.pending_trash = Some(path.to_path_buf());
                    }
                }
                if let Some(record) = self.observe.last_trashed.clone() {
                    ui.add_space(6.0);
                    if ui.button("Undo last trash move").clicked() {
                        match self.restore_trashed_path(&record) {
                            Ok(restored) => {
                                self.observe.last_trashed = None;
                                self.observe.action_message =
                                    Some(format!("Restored {}.", restored.display()));
                            }
                            Err(error) => self.observe.action_message = Some(error),
                        }
                    }
                }
            });
    }

    fn create_from_action_name(&mut self, directory: &Path, kind: CreateKind) {
        let name = self.observe.action_name.clone();
        match self.create_project_item(directory, &name, kind) {
            Ok(created) => {
                self.observe.action_name.clear();
                self.observe.action_message = Some(format!("Created {}.", created.display()));
            }
            Err(error) => self.observe.action_message = Some(error),
        }
    }

}
