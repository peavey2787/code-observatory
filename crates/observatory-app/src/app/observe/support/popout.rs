use eframe::egui::{self, RichText};

use super::{canvas, model::VisualGraph};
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
        let graph = self
            .build_observe_graph(snapshot)
            .selected_subgraph(&popout.node_ids);
        let title = format!("Selected Observe graph · {} items", graph.nodes.len());
        let mut keep_open = true;
        let focus_before = self.observe.focus_path.clone();

        context.show_viewport_immediate(
            egui::ViewportId::from_hash_of("observe-selected-nodes"),
            egui::ViewportBuilder::default()
                .with_title(title)
                .with_inner_size([1_100.0, 820.0]),
            |child_context, _class| {
                popout.swap_camera(&mut self.observe);
                egui::CentralPanel::default().show(child_context, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("observe-selected-popout-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            widgets::page_title(
                                ui,
                                "Selected Observe graph",
                                "This window contains only the nodes selected with Ctrl-click.",
                            );
                            self.observe_top_sections(ui, snapshot);
                            ui.add_space(10.0);
                            self.observe_breadcrumb_section(ui, snapshot);
                            ui.add_space(10.0);
                            self.observe_popout_graph_section(ui, snapshot, &graph);
                        });
                });
                popout.swap_camera(&mut self.observe);
                if child_context.input(|input| input.viewport().close_requested()) {
                    keep_open = false;
                }
            },
        );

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
    ) {
        let colors = self.observe.settings.observe.colors.clone();
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                widgets::section_title(ui, "Graph view");
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{} selected items · {}",
                            graph.nodes.len(),
                            self.observe.settings.observe.view.label(),
                        ))
                        .small()
                        .color(MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
                self.observe_graph_toolbar(ui, snapshot, false);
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
