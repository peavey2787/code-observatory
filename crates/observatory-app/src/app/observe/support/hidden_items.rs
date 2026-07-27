use eframe::egui::{self, RichText};
use observatory_project_state::HiddenObserveNode;

use crate::theme::MUTED;

pub(crate) fn toggle_button(ui: &mut egui::Ui, open: &mut bool, hidden_count: usize) {
    if ui
        .button(format!("View hidden items ({hidden_count})"))
        .clicked()
    {
        *open = !*open;
    }
}

pub(crate) fn show_window(
    context: &egui::Context,
    open: &mut bool,
    hidden_nodes: &mut Vec<HiddenObserveNode>,
) -> bool {
    let mut changed = false;
    egui::Window::new("Hidden Observe nodes")
        .id(egui::Id::new("observe-hidden-nodes-window"))
        .open(open)
        .default_width(440.0)
        .resizable(true)
        .show(context, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Hidden folders also hide their complete subtree until restored.",
                    )
                    .small()
                    .color(MUTED),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Hidden nodes").strong());
                if !hidden_nodes.is_empty() && ui.small_button("Show all nodes").clicked() {
                    hidden_nodes.clear();
                    changed = true;
                }
            });
            if hidden_nodes.is_empty() {
                ui.label(RichText::new("No nodes are hidden.").small().color(MUTED));
                return;
            }

            egui::ScrollArea::vertical()
                .id_salt("observe-hidden-nodes-scroll")
                .max_height(420.0)
                .show(ui, |ui| {
                    let mut restore_index = None;
                    for (index, hidden) in hidden_nodes.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            let display = hidden.path.as_ref().map_or_else(
                                || hidden.label.clone(),
                                |path| format!("{} · {}", hidden.label, path.display()),
                            );
                            ui.add(
                                egui::Label::new(RichText::new(display).small().monospace())
                                    .wrap(),
                            );
                            if ui.small_button("Show").clicked() {
                                restore_index = Some(index);
                            }
                        });
                    }
                    if let Some(index) = restore_index {
                        hidden_nodes.remove(index);
                        changed = true;
                    }
                });
        });
    changed
}
