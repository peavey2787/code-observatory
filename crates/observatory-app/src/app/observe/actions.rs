use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};
use observatory_domain::{Confidence, ProjectSnapshot};
use observatory_project_state::{DepthAppearance, ObserveViewKind, RgbColor};

use super::{
    clipboard::{ClipboardRequest, ClipboardResult},
    model::ObserveSelection,
};
use crate::{
    app::{ObservatoryApp, View},
    theme::{ACCENT, MUTED},
    widgets,
};

impl ObservatoryApp {
    pub(super) fn observe_actions_panel(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &ProjectSnapshot,
        scroll_content: bool,
    ) {
        let panel_width = ui.available_width().max(1.0);
        ui.set_width(panel_width);

        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Actions").size(17.0).strong());
            if ui.small_button("Hide actions").clicked() {
                self.observe.settings.observe.show_actions_panel = false;
                self.persist_observe_settings(false);
            }
        });
        ui.add_space(6.0);
        if self.observe.clipboard_job.is_running() {
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.label(RichText::new("Preparing clipboard export…").color(MUTED));
            });
        }
        if let Some(message) = &self.observe.action_message {
            ui.add(egui::Label::new(RichText::new(message).color(MUTED)).wrap());
            ui.add_space(6.0);
        }

        let selection = self.observe.selection.clone();
        let content_width = (panel_width - 4.0).max(1.0);
        if scroll_content {
            egui::ScrollArea::vertical()
                .id_salt("observe-selection-actions-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(content_width);
                    self.render_selection_actions(ui, snapshot, selection);
                });
        } else {
            ui.set_width(content_width);
            self.render_selection_actions(ui, snapshot, selection);
        }
    }

    fn render_selection_actions(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &ProjectSnapshot,
        selection: Option<ObserveSelection>,
    ) {
        match selection {
            None => self.empty_actions_panel(ui),
            Some(ObserveSelection::Directory(path)) => {
                self.directory_actions(ui, snapshot, &path);
            }
            Some(ObserveSelection::File(file_id)) => {
                self.file_actions(ui, snapshot, &file_id);
            }
            Some(ObserveSelection::PathFile(path)) => {
                self.physical_file_actions(ui, snapshot, &path);
            }
            Some(ObserveSelection::Symbol(symbol_id)) => {
                self.symbol_actions(ui, snapshot, &symbol_id);
            }
            Some(ObserveSelection::Reference(edge_id))
            | Some(ObserveSelection::UnresolvedReference(edge_id)) => {
                self.reference_actions(ui, snapshot, &edge_id);
            }
            Some(ObserveSelection::Depth(depth)) => self.depth_actions(ui, depth),
        }
        ui.add_space(12.0);
    }

    fn depth_actions(&mut self, ui: &mut egui::Ui, depth: usize) {
        self.selection_heading(
            ui,
            format!("Depth {depth}"),
            "Depth background",
            Confidence::Exact,
        );
        ui.add(
            egui::Label::new(
                RichText::new(
                    "This name, description, and color are stored only for the current project.",
                )
                .small()
                .color(MUTED),
            )
            .wrap(),
        );
        ui.add_space(8.0);

        let existing = self
            .observe
            .settings
            .observe
            .depth_appearances
            .iter()
            .find(|appearance| appearance.depth == depth)
            .cloned();
        let had_existing = existing.is_some();
        let mut appearance = existing.unwrap_or_else(|| DepthAppearance {
            depth,
            color: default_depth_color(depth),
            ..DepthAppearance::default()
        });
        let mut changed = false;
        ui.label("Name");
        changed |= ui
            .add(
                egui::TextEdit::singleline(&mut appearance.name)
                    .hint_text("Application layer")
                    .desired_width(ui.available_width().max(1.0)),
            )
            .changed();
        ui.label("Description");
        changed |= ui
            .add(
                egui::TextEdit::multiline(&mut appearance.description)
                    .hint_text("What this depth represents in this project")
                    .desired_rows(3)
                    .desired_width(ui.available_width().max(1.0)),
            )
            .changed();
        ui.horizontal_wrapped(|ui| {
            ui.label("Background color");
            let mut components = appearance.color.components();
            if ui.color_edit_button_srgb(&mut components).changed() {
                appearance.color.set_components(components);
                changed = true;
            }
        });

        if changed {
            upsert_depth_appearance(
                &mut self.observe.settings.observe.depth_appearances,
                appearance,
            );
            self.observe.settings_dirty = true;
        }
        if had_existing && widgets::full_width_button(ui, "Reset depth appearance").clicked()
        {
            self.observe
                .settings
                .observe
                .depth_appearances
                .retain(|appearance| appearance.depth != depth);
            self.observe.settings_dirty = true;
        }
    }

    pub(crate) fn poll_observe_clipboard(&mut self, context: &egui::Context) {
        let Some(result) = self.observe.clipboard_job.poll() else {
            return;
        };
        match result {
            Ok(ClipboardResult { text, message }) => {
                context.copy_text(text);
                self.observe.action_message = Some(message);
            }
            Err(error) => self.observe.action_message = Some(error),
        }
        context.request_repaint();
    }

    fn empty_actions_panel(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Select a node or dependency link.").color(MUTED));
        ui.add_space(8.0);
        ui.add(
            egui::Label::new(
                RichText::new(
                    concat!(
                        "Files and folders expose navigation, clipboard, and guarded ",
                        "file-management actions. Inferred links expose confidence corrections."
                    ),
                )
                .small()
                .color(MUTED),
            )
            .wrap(),
        );
        let saved = self.observe.settings.reference_corrections.clone();
        if saved.is_empty() {
            return;
        }
        ui.add_space(12.0);
        egui::CollapsingHeader::new(format!("Saved link corrections ({})", saved.len()))
            .default_open(false)
            .show(ui, |ui| {
                for correction in saved {
                    let summary = if correction.suppressed {
                        "suppressed"
                    } else if correction.target_symbol_id.is_some() {
                        "retargeted"
                    } else {
                        "confidence override"
                    };
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{} · {} · {:.0}%",
                                &correction.edge_id[..correction.edge_id.len().min(8)],
                                summary,
                                correction.confidence.score() * 100.0,
                            ))
                            .small()
                            .monospace(),
                        )
                        .wrap(),
                    );
                    if ui.small_button("Remove correction").clicked() {
                        self.clear_reference_correction(&correction.edge_id);
                    }
                    ui.add_space(5.0);
                }
            });
    }

    fn directory_actions(&mut self, ui: &mut egui::Ui, snapshot: &ProjectSnapshot, path: &Path) {
        self.selection_heading(ui, display_directory(path), "Folder", Confidence::Exact);
        ui.add(
            egui::Label::new(
                RichText::new("Physical containment comes directly from the filesystem.")
                    .small()
                    .color(MUTED),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        widgets::section_title(ui, "Clipboard and navigation");
        if widgets::full_width_button(ui, "Copy path").clicked() {
            ui.ctx().copy_text(self.display_project_path(path));
            self.observe.action_message = Some("Folder path copied.".to_owned());
        }
        if widgets::full_width_button(ui, "Reveal in file manager").clicked() {
            let result = self.reveal_project_path(path);
            self.record_action_result(result, "Opened the folder.");
        }
        if widgets::full_width_button(ui, "Copy folder listing").clicked() {
            self.start_clipboard_export(ClipboardRequest::FolderManifest {
                directory: path.to_path_buf(),
                files: files_in_directory(snapshot, path),
            });
        }
        let copy_all = widgets::full_width_button(ui, "Copy all files as text").on_hover_text(
            concat!(
                "Combines every observed file. UTF-8 stays unchanged; binary bytes are ",
                "encoded as hexadecimal text."
            ),
        );
        if copy_all.clicked() {
            self.start_clipboard_export(ClipboardRequest::FolderText {
                directory: path.to_path_buf(),
                files: files_in_directory(snapshot, path),
            });
        }
        ui.add_space(8.0);
        widgets::section_title(ui, "Observe");
        if widgets::full_width_button(ui, "Focus this folder").clicked() {
            self.observe.focus_path = path.to_path_buf();
            self.observe.settings.observe.view = ObserveViewKind::Topology;
            self.observe.reset_camera();
            self.persist_observe_settings(false);
        }
        if widgets::full_width_button(ui, "Show project root").clicked() {
            self.observe.focus_path = PathBuf::new();
            self.observe.selection = Some(ObserveSelection::Directory(PathBuf::new()));
            self.observe.reset_camera();
        }
        self.file_management(ui, path, true);
    }

    fn file_actions(&mut self, ui: &mut egui::Ui, snapshot: &ProjectSnapshot, file_id: &str) {
        let Some(file) = snapshot.file(file_id) else {
            ui.label("The selected file is no longer present.");
            return;
        };
        self.selection_heading(
            ui,
            file.relative_path.display().to_string(),
            file.language.display_name(),
            Confidence::Exact,
        );
        ui.horizontal_wrapped(|ui| {
            widgets::badge(ui, &format!("{} lines", file.total_lines), ACCENT);
            widgets::badge(ui, &format!("{} functions", file.function_count), ACCENT);
            widgets::badge(ui, &format!("complexity {}", file.complexity), ACCENT);
        });
        ui.add_space(8.0);
        widgets::section_title(ui, "File actions");
        if widgets::full_width_button(ui, "Open in editor").clicked() {
            self.open_in_editor(&file.relative_path);
        }
        if file
            .relative_path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("sh"))
            && widgets::full_width_button(ui, "Run shell script").clicked()
        {
            let result = self.run_shell_script(&file.relative_path);
            self.record_action_result(result, "Shell script opened in a terminal.");
        }
        if widgets::full_width_button(ui, "Copy file contents").clicked() {
            self.start_clipboard_export(ClipboardRequest::FileText(file.relative_path.clone()));
        }
        if widgets::full_width_button(ui, "Copy path").clicked() {
            ui.ctx().copy_text(self.display_project_path(&file.relative_path));
            self.observe.action_message = Some("File path copied.".to_owned());
        }
        if widgets::full_width_button(ui, "Reveal in file manager").clicked() {
            let result = self.reveal_project_path(&file.relative_path);
            self.record_action_result(result, "Opened the containing folder.");
        }
        ui.add_space(8.0);
        widgets::section_title(ui, "Explore");
        if widgets::full_width_button(ui, "Show symbols").clicked() {
            self.observe.set_view(ObserveViewKind::Symbols);
            self.persist_observe_settings(false);
        }
        if widgets::full_width_button(ui, "Show dependencies").clicked() {
            self.observe.set_view(ObserveViewKind::Dependencies);
            self.persist_observe_settings(false);
        }
        self.file_management(ui, &file.relative_path, false);
    }

    fn symbol_actions(&mut self, ui: &mut egui::Ui, snapshot: &ProjectSnapshot, symbol_id: &str) {
        let Some(symbol) = snapshot.symbols.iter().find(|symbol| symbol.id == symbol_id) else {
            ui.label("The selected symbol is no longer present.");
            return;
        };
        self.selection_heading(
            ui,
            symbol.name.clone(),
            &format!("{:?} · {:?}", symbol.kind, symbol.visibility),
            Confidence::Exact,
        );
        ui.add(egui::Label::new(RichText::new(&symbol.signature).monospace()).wrap());
        ui.label(format!(
            "Lines {}–{} · complexity {}",
            symbol.range.start_line, symbol.range.end_line, symbol.complexity
        ));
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
        ui.add_space(8.0);
        widgets::section_title(ui, "Symbol actions");
        if widgets::full_width_button(ui, "Copy signature").clicked() {
            ui.ctx().copy_text(symbol.signature.clone());
            self.observe.action_message = Some("Symbol signature copied.".to_owned());
        }
        if let Some(file) = snapshot.file(&symbol.file_id) {
            if widgets::full_width_button(ui, "Open containing file").clicked() {
                self.open_in_editor(&file.relative_path);
            }
            if widgets::full_width_button(ui, "Copy file path").clicked() {
                ui.ctx().copy_text(self.display_project_path(&file.relative_path));
                self.observe.action_message = Some("Containing file path copied.".to_owned());
            }
        }
    }

    pub(super) fn selection_heading(
        &self,
        ui: &mut egui::Ui,
        title: String,
        kind: &str,
        confidence: Confidence,
    ) {
        ui.add(egui::Label::new(RichText::new(title).size(17.0).strong()).wrap());
        ui.label(RichText::new(kind).color(MUTED));
        widgets::confidence_badge(ui, confidence);
    }

    pub(super) fn start_clipboard_export(&mut self, request: ClipboardRequest) {
        let Some(root) = self.root.clone() else {
            self.observe.action_message = Some("No project is open.".to_owned());
            return;
        };
        match self.observe.clipboard_job.start(root, request) {
            Ok(()) => {
                self.observe.action_message = Some("Preparing clipboard export…".to_owned());
            }
            Err(error) => self.observe.action_message = Some(error),
        }
    }

    pub(super) fn open_in_editor(&mut self, relative: &Path) {
        self.load_editor(relative);
        self.current_view = View::Editor;
    }

    pub(super) fn display_project_path(&self, relative: &Path) -> String {
        self.root.as_ref().map_or_else(
            || relative.display().to_string(),
            |root| root.join(relative).display().to_string(),
        )
    }

    pub(super) fn record_action_result(&mut self, result: Result<(), String>, success: &str) {
        self.observe.action_message = Some(match result {
            Ok(()) => success.to_owned(),
            Err(error) => error,
        });
    }
}

fn files_in_directory(snapshot: &ProjectSnapshot, directory: &Path) -> Vec<PathBuf> {
    snapshot
        .project_entries
        .iter()
        .filter(|entry| {
            entry.kind == observatory_domain::ProjectEntryKind::File
                && entry.relative_path.starts_with(directory)
        })
        .map(|entry| entry.relative_path.clone())
        .collect()
}

fn display_directory(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        "Project root".to_owned()
    } else {
        path.display().to_string()
    }
}


fn upsert_depth_appearance(
    appearances: &mut Vec<DepthAppearance>,
    replacement: DepthAppearance,
) {
    if let Some(existing) = appearances
        .iter_mut()
        .find(|appearance| appearance.depth == replacement.depth)
    {
        *existing = replacement;
    } else {
        appearances.push(replacement);
        appearances.sort_by_key(|appearance| appearance.depth);
    }
}

fn default_depth_color(depth: usize) -> RgbColor {
    if depth % 2 == 0 {
        RgbColor::new(91, 168, 255)
    } else {
        RgbColor::new(145, 155, 173)
    }
}
