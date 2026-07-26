use eframe::egui::{self, RichText};

use super::{ObservatoryApp, View};
use crate::{theme::{ACCENT, MUTED}, widgets};

impl ObservatoryApp {
    pub(crate) fn explorer_view(&mut self, ui: &mut egui::Ui) {
        widgets::page_title(ui, "Code map", "Navigate physical files, Tree-sitter symbols, and resolved references without opening an editor.");
        let Some(snapshot) = self.snapshot.clone() else {
            ui.spinner();
            return;
        };
        ui.horizontal(|ui| {
            ui.label("Search");
            ui.add(egui::TextEdit::singleline(&mut self.explorer_search).hint_text("path or symbol…").desired_width(340.0));
            ui.label(RichText::new(format!("{} files · {} symbols", snapshot.files.len(), snapshot.symbols.len())).color(MUTED));
        });
        ui.add_space(10.0);

        let available = ui.available_size();
        ui.allocate_ui_with_layout(available, egui::Layout::left_to_right(egui::Align::TOP), |ui| {
            ui.set_height(available.y);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width((available.x * 0.43).max(360.0));
                ui.set_height(available.y - 8.0);
                widgets::section_title(ui, "Files");
                let query = self.explorer_search.to_ascii_lowercase();
                egui::ScrollArea::vertical().id_salt("file_tree").show(ui, |ui| {
                    for file in snapshot.files.iter().filter(|file| {
                        query.is_empty()
                            || file.relative_path.to_string_lossy().to_ascii_lowercase().contains(&query)
                            || snapshot.symbols_in_file(&file.id).iter().any(|symbol| symbol.name.to_ascii_lowercase().contains(&query))
                    }) {
                        let selected = self.selected_file.as_deref() == Some(file.id.as_str());
                        let depth = file.relative_path.components().count().saturating_sub(1);
                        ui.horizontal(|ui| {
                            ui.add_space(depth.min(6) as f32 * 8.0);
                            let label = format!("{}  {}", language_glyph(file.language), file.relative_path.display());
                            if ui.selectable_label(selected, label).clicked() {
                                self.selected_file = Some(file.id.clone());
                                self.selected_symbol = None;
                            }
                        });
                    }
                });
            });
            ui.add_space(10.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width((available.x * 0.55).max(480.0));
                ui.set_height(available.y - 8.0);
                let Some(file_id) = self.selected_file.clone() else {
                    widgets::empty_state(ui, "Select a file", "File metrics, symbols, callers, and imports appear here.");
                    return;
                };
                let Some(file) = snapshot.file(&file_id) else {
                    widgets::empty_state(ui, "File no longer exists", "The background review will reconcile the selection.");
                    return;
                };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(file.relative_path.display().to_string()).size(18.0).strong());
                        ui.label(RichText::new(file.language.display_name()).color(MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Edit safely").clicked() {
                            self.load_editor(&file.relative_path);
                            self.current_view = View::Editor;
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    widgets::badge(ui, &format!("{} lines", file.total_lines), ACCENT);
                    widgets::badge(ui, &format!("{} functions", file.function_count), ACCENT);
                    widgets::badge(ui, &format!("complexity {}", file.complexity), ACCENT);
                    widgets::badge(ui, &format!("readability {:.0}", file.readability_score), ACCENT);
                    widgets::badge(ui, &format!("dup {:.1}%", file.duplication_percent), ACCENT);
                });
                widgets::horizontal_rule(ui);
                widgets::section_title(ui, "Symbols");
                egui::ScrollArea::vertical().id_salt("symbols").max_height(320.0).show(ui, |ui| {
                    let symbols = snapshot.symbols_in_file(&file.id);
                    if symbols.is_empty() {
                        ui.label(RichText::new("No definitions extracted for this file type.").color(MUTED));
                    }
                    for symbol in symbols {
                        let selected = self.selected_symbol.as_deref() == Some(symbol.id.as_str());
                        let label = format!("{:?}  {}  L{}–{}", symbol.kind, symbol.name, symbol.range.start_line, symbol.range.end_line);
                        if ui.selectable_label(selected, label).clicked() {
                            self.selected_symbol = Some(symbol.id.clone());
                        }
                    }
                });
                if let Some(symbol_id) = self.selected_symbol.clone() {
                    if let Some(symbol) = snapshot.symbols.iter().find(|symbol| symbol.id == symbol_id) {
                        widgets::horizontal_rule(ui);
                        ui.label(RichText::new(&symbol.qualified_name).strong());
                        ui.label(RichText::new(&symbol.signature).monospace().color(MUTED));
                        ui.label(format!("{} lines · complexity {} · {:?}", symbol.line_count, symbol.complexity, symbol.visibility));
                        let incoming = snapshot
                            .references
                            .iter()
                            .filter(|edge| edge.target_symbol.as_deref() == Some(symbol.id.as_str()))
                            .collect::<Vec<_>>();
                        let outgoing = snapshot
                            .references
                            .iter()
                            .filter(|edge| edge.source_symbol.as_deref() == Some(symbol.id.as_str()))
                            .collect::<Vec<_>>();
                        ui.label(format!("{} incoming · {} outgoing references", incoming.len(), outgoing.len()));
                        ui.columns(2, |columns| {
                            columns[0].label(RichText::new("Incoming").strong());
                            columns[1].label(RichText::new("Outgoing").strong());
                            egui::ScrollArea::vertical()
                                .id_salt("incoming_references")
                                .max_height(150.0)
                                .show(&mut columns[0], |ui| {
                                    if incoming.is_empty() {
                                        ui.label(RichText::new("No resolved callers").small().color(MUTED));
                                    }
                                    for edge in incoming {
                                        let Some(source_file) = snapshot.file(&edge.source_file) else {
                                            continue;
                                        };
                                        let label = format!(
                                            "{}:{}  {}",
                                            source_file.relative_path.display(),
                                            edge.line,
                                            edge.referenced_name
                                        );
                                        if ui.small_button(label).clicked() {
                                            self.selected_file = Some(source_file.id.clone());
                                            self.selected_symbol = edge.source_symbol.clone();
                                        }
                                    }
                                });
                            egui::ScrollArea::vertical()
                                .id_salt("outgoing_references")
                                .max_height(150.0)
                                .show(&mut columns[1], |ui| {
                                    if outgoing.is_empty() {
                                        ui.label(RichText::new("No extracted calls or imports").small().color(MUTED));
                                    }
                                    for edge in outgoing {
                                        let destination = edge
                                            .target_file
                                            .as_ref()
                                            .and_then(|id| snapshot.file(id));
                                        let label = destination.map_or_else(
                                            || format!("L{}  {}", edge.line, edge.referenced_name),
                                            |file| format!(
                                                "{}  {}",
                                                file.relative_path.display(),
                                                edge.referenced_name
                                            ),
                                        );
                                        if ui.small_button(label).clicked() {
                                            if let Some(file) = destination {
                                                self.selected_file = Some(file.id.clone());
                                                self.selected_symbol = edge.target_symbol.clone();
                                            }
                                        }
                                    }
                                });
                        });
                    }
                }
            });
        });
    }
}

fn language_glyph(language: observatory_domain::LanguageKind) -> &'static str {
    match language {
        observatory_domain::LanguageKind::Rust => "R",
        observatory_domain::LanguageKind::Python => "Py",
        observatory_domain::LanguageKind::JavaScript => "JS",
        observatory_domain::LanguageKind::TypeScript | observatory_domain::LanguageKind::Tsx => "TS",
        observatory_domain::LanguageKind::Go => "Go",
        observatory_domain::LanguageKind::Cpp => "C++",
        observatory_domain::LanguageKind::CSharp => "C#",
        _ => "·",
    }
}
