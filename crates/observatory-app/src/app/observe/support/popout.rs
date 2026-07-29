use eframe::egui::{self, Align, Layout, RichText};

use super::{
    canvas, hidden_items,
    model::{EXPANSION_BATCH_SIZE, VisualGraph},
};
use crate::{app::ObservatoryApp, theme::MUTED, widgets};

impl ObservatoryApp {
    pub(super) fn show_observe_popout(
        &mut self,
        context: &egui::Context,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        let Some(mut popout) = self.observe_popout.take() else {
            return;
        };
        popout.swap_view_state(&mut self.observe);
        if self.observe.advance_expansion(EXPANSION_BATCH_SIZE) {
            context.request_repaint();
        }
        let full_graph = self.build_observe_graph(snapshot);
        let graph = popout.projected_graph(&full_graph);
        let title = format!("Selected Observe graph · {} items", graph.nodes.len());
        let mut keep_open = true;
        let focus_before = self.observe.focus_path.clone();
        let mut locked_to_selection = popout.locked_to_selection;

        context.show_viewport_immediate(
            egui::ViewportId::from_hash_of("observe-selected-nodes"),
            egui::ViewportBuilder::default()
                .with_title(title)
                .with_inner_size([1_100.0, 820.0]),
            |child_context, _class| {
                egui::CentralPanel::default().show(child_context, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("observe-selected-popout-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            widgets::page_title(
                                ui,
                                "Selected Observe graph",
                                "Inspect a selected scope or unlock the graph to navigate the full project.",
                            );
                            self.observe_top_sections(ui, snapshot);
                            ui.add_space(10.0);
                            self.observe_breadcrumb_section(ui, snapshot);
                            ui.add_space(10.0);
                            self.observe_popout_graph_section(
                                ui,
                                snapshot,
                                graph.as_ref(),
                                &mut locked_to_selection,
                            );
                        });
                });
                let _ = hidden_items::show_window(
                    child_context,
                    &mut self.observe.hidden_items_open,
                    &mut self.observe.settings.observe.hidden_nodes,
                );
                if child_context.input(|input| input.viewport().close_requested()) {
                    keep_open = false;
                }
            },
        );

        popout.locked_to_selection = locked_to_selection;
        popout.swap_view_state(&mut self.observe);
        if self.observe.focus_path != focus_before {
            self.observe.branch_offsets.clear();
            self.observe.reset_camera();
        }
        if keep_open {
            self.observe_popout = Some(popout);
        }
    }

    fn observe_popout_graph_section(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        graph: &VisualGraph,
        locked_to_selection: &mut bool,
    ) {
        let colors = self.observe.settings.observe.colors.clone();
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                widgets::section_title(ui, "Graph view");
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    let label = if *locked_to_selection {
                        "🔒 Locked to selected items"
                    } else {
                        "🔓 Unlocked · showing all visible items"
                    };
                    if ui
                        .add_sized([260.0, 34.0], egui::Button::new(label))
                        .on_hover_text(
                            "Locked mode shows exactly the selected nodes. Unlock to browse and expand the complete project tree.",
                        )
                        .clicked()
                    {
                        *locked_to_selection = !*locked_to_selection;
                        self.observe.realign_tree();
                    }
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{} visible items · {}",
                            graph.nodes.len(),
                            self.observe.settings.observe.view.label(),
                        ))
                        .small()
                        .color(MUTED),
                    )
                    .wrap(),
                );
                if *locked_to_selection {
                    ui.label(RichText::new("Locked mode contains only the explicitly selected nodes at every depth. Unlock to reveal or expand other files and folders.").small().color(MUTED));
                }
                ui.add_space(8.0);
                let expansion_roots = None;
                self.observe_graph_toolbar(
                    ui,
                    snapshot,
                    false,
                    !*locked_to_selection,
                    expansion_roots,
                );
                ui.separator();
                if graph.nodes.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "The selected nodes are not visible under the current filters.",
                            )
                            .color(MUTED),
                        )
                        .wrap(),
                    );
                } else {
                    canvas::show(ui, graph, &mut self.observe, &colors);
                }
                ui.add_space(12.0);
            });
    }
}
