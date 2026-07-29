mod actions;
mod breadcrumbs;
mod canvas;
#[path = "support/canvas_bands.rs"]
mod canvas_bands;
#[path = "support/canvas_nodes.rs"]
mod canvas_nodes;
mod clipboard;
mod custom_categories;
mod dependencies;
#[path = "support/depth_actions.rs"]
mod depth_actions;
mod file_manager;
mod filters;
mod graph_toolbar;
mod inspect;
#[path = "support/hidden_items.rs"]
mod hidden_items;
#[path = "support/hidden_nodes.rs"]
mod hidden_nodes;
mod layout;
mod management;
mod model;
mod palette;
mod physical_file_actions;
#[path = "support/popout.rs"]
mod popout;
mod reference_actions;
mod settings_panel;
mod shell_runner;
mod symbols;
mod topology;
#[path = "support/tree_layout.rs"]
mod tree_layout;

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::Arc,
};

use eframe::egui::{self, RichText};
use observatory_project_state::{
    ObserveQuickFilter, ObserveViewKind, save_project_settings,
};

pub(crate) use model::{
    InspectCache, ObserveGraphCache, ObservePopout, ObserveSelection, ObserveState,
};
pub(crate) use topology::TopologyCache;
use model::{EXPANSION_BATCH_SIZE, VisualGraph};

use super::{ObservatoryApp, View};
use crate::{theme::MUTED, widgets};

impl ObservatoryApp {
    pub(crate) fn observe_view(&mut self, ui: &mut egui::Ui) {
        let Some(snapshot) = self.snapshot.clone() else {
            widgets::page_title(
                ui,
                "Observe",
                "Preparing the project architecture and reference model.",
            );
            ui.spinner();
            return;
        };

        widgets::scroll_page(ui, "observe-page-scroll", |ui| {
            widgets::page_title(
                ui,
                "Observe",
                concat!(
                    "Start with the architecture, then drill into symbols and dependency links ",
                    "without losing project context."
                ),
            );
            self.observe_top_sections(ui, &snapshot);
            ui.add_space(10.0);
            self.observe_breadcrumb_section(ui, &snapshot);
            if let Some(message) = &self.observe.message {
                ui.add_space(6.0);
                ui.add(egui::Label::new(RichText::new(message).color(MUTED)).wrap());
            }
            ui.add_space(10.0);
            if self.observe.advance_expansion(EXPANSION_BATCH_SIZE) {
                ui.ctx().request_repaint();
            }
            let graph = self.build_observe_graph(&snapshot);
            self.observe_graph_section(ui, &snapshot, graph.as_ref());
        });
        let context = ui.ctx().clone();
        self.show_observe_popout(&context, &snapshot);
        inspect::show(self, &context, &snapshot);
        self.finish_observe_interactions(&snapshot);
        if hidden_items::show_window(
            ui.ctx(),
            &mut self.observe.hidden_items_open,
            &mut self.observe.settings.observe.hidden_nodes,
        ) {
            self.persist_observe_settings(false);
        }
        self.observe_palette_editor(ui.ctx());
    }

    fn observe_top_sections(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        if ui.available_width() >= 900.0 {
            let gap = 10.0_f32;
            let column_width = ((ui.available_width() - gap) * 0.5).max(1.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(column_width, 360.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.observe_filters_frame(ui, snapshot, true),
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(column_width, 360.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.observe_actions_frame(ui, snapshot, true),
                );
            });
        } else {
            egui::CollapsingHeader::new("Filters and view settings")
                .default_open(false)
                .show(ui, |ui| self.observe_filters_frame(ui, snapshot, false));
            ui.add_space(8.0);
            egui::CollapsingHeader::new("Actions")
                .default_open(true)
                .show(ui, |ui| self.observe_actions_frame(ui, snapshot, false));
        }
    }

    fn observe_filters_frame(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        scroll: bool,
    ) {
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                widgets::section_title(ui, "Filters and view settings");
                if scroll {
                    egui::ScrollArea::vertical()
                        .id_salt("observe-filters-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.observe_settings_content(ui, snapshot));
                } else {
                    self.observe_settings_content(ui, snapshot);
                }
            });
    }

    fn observe_actions_frame(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
        scroll: bool,
    ) {
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                if self.observe.settings.observe.show_actions_panel {
                    self.observe_actions_panel(ui, snapshot, scroll);
                } else {
                    widgets::section_title(ui, "Actions");
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Actions are hidden. Enable them in Filters and view settings.",
                            )
                            .color(MUTED),
                        )
                        .wrap(),
                    );
                }
            });
    }

    fn observe_breadcrumb_section(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                widgets::section_title(ui, "Breadcrumbs");
                if let Some(action) = breadcrumbs::show(
                    ui,
                    snapshot,
                    &self.observe,
                    self.selected_file.as_deref(),
                ) {
                    self.apply_breadcrumb(action);
                }
            });
    }

    fn observe_graph_section(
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
                        RichText::new(self.observe.settings.observe.view.label())
                            .small()
                            .color(MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
                self.observe_graph_toolbar(ui, snapshot, true, true, None);
                ui.separator();
                canvas::show(ui, graph, &mut self.observe, &colors);
                ui.add_space(12.0);
            });
    }

    fn finish_observe_interactions(
        &mut self,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        self.synchronize_observe_selection(snapshot);
        if self.observe.settings_dirty {
            self.observe.settings_dirty = false;
            self.persist_observe_settings(false);
        }
        let Some(path) = self.observe.pending_open_file.take() else {
            return;
        };
        if !snapshot.project_entries.iter().any(|entry| {
            entry.relative_path == path
                && entry.kind == observatory_domain::ProjectEntryKind::File
        }) {
            self.observe.action_message =
                Some("The double-clicked file is no longer present.".to_owned());
            return;
        }
        self.load_editor(&path);
        self.current_view = View::Editor;
    }

    fn synchronize_observe_selection(
        &mut self,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) {
        match self.observe.selection.as_ref() {
            Some(ObserveSelection::File(file_id)) => {
                self.selected_file = Some(file_id.clone());
                self.selected_symbol = None;
            }
            Some(ObserveSelection::PathFile(_)) => {
                self.selected_file = None;
                self.selected_symbol = None;
            }
            Some(ObserveSelection::Symbol(symbol_id)) => {
                self.selected_symbol = Some(symbol_id.clone());
                self.selected_file = snapshot
                    .symbols
                    .iter()
                    .find(|symbol| symbol.id.as_str() == symbol_id.as_str())
                    .map(|symbol| symbol.file_id.clone());
            }
            Some(ObserveSelection::Reference(edge_id))
            | Some(ObserveSelection::UnresolvedReference(edge_id)) => {
                if let Some(edge) = snapshot
                    .references
                    .iter()
                    .find(|edge| edge.id.as_str() == edge_id.as_str())
                {
                    self.selected_file = Some(edge.source_file.clone());
                    self.selected_symbol = edge.source_symbol.clone();
                }
            }
            Some(
                ObserveSelection::Directory(_)
                | ObserveSelection::Depth { .. },
            ) => {
                self.selected_file = None;
                self.selected_symbol = None;
            }
            None => {}
        }
    }

    fn observe_palette_editor(&mut self, context: &egui::Context) {
        let action = palette::show_editor(
            context,
            &mut self.observe.palette_editor_open,
            &mut self.observe.palette_draft,
        );
        match action {
            palette::PaletteAction::None => {}
            palette::PaletteAction::Save => {
                self.observe.settings.observe.colors = self.observe.palette_draft.clone();
                self.observe.palette_editor_open = false;
                self.persist_observe_settings(false);
            }
            palette::PaletteAction::Cancel => {
                self.observe.palette_editor_open = false;
                self.observe.palette_draft = self.observe.settings.observe.colors.clone();
            }
        }
    }

    fn apply_breadcrumb(&mut self, action: breadcrumbs::BreadcrumbAction) {
        match action {
            breadcrumbs::BreadcrumbAction::FocusDirectory(path) => {
                self.observe.settings.observe.view = ObserveViewKind::Topology;
                self.observe.set_topology_focus(path);
                self.persist_observe_settings(false);
            }
            breadcrumbs::BreadcrumbAction::SelectFile(file_id) => {
                self.selected_file = Some(file_id.clone());
                self.observe.selection = Some(ObserveSelection::File(file_id));
                self.observe.reset_camera();
            }
            breadcrumbs::BreadcrumbAction::SelectPathFile(path) => {
                self.selected_file = None;
                self.observe.selection = Some(ObserveSelection::PathFile(path));
                self.observe.reset_camera();
            }
        }
    }

    fn build_observe_graph(
        &mut self,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) -> Arc<VisualGraph> {
        let cache_key = self.observe_graph_cache_key(snapshot);
        if let Some(cache) = self
            .observe
            .graph_cache
            .as_ref()
            .filter(|cache| cache.key == cache_key)
        {
            return Arc::clone(&cache.graph);
        }

        let mut graph = match self.observe.settings.observe.view {
            ObserveViewKind::Topology => self.topology_cache.build(
                snapshot,
                &self.observe.focus_path,
                &self.observe.expanded_directories,
                &self.observe.search,
            ),
            ObserveViewKind::Symbols => symbols::build(
                snapshot,
                self.selected_file.as_deref(),
                self.observe.settings.observe.show_low_confidence,
                &self.observe.search,
            ),
            ObserveViewKind::Dependencies => dependencies::build(
                snapshot,
                self.selected_file.as_deref(),
                self.observe.settings.observe.layers_shown,
                self.observe.settings.observe.show_low_confidence,
                &self.observe.search,
            ),
        };
        graph.revision = cache_key;
        let quick_filter = if self.observe.settings.observe.view == ObserveViewKind::Topology {
            self.observe.settings.observe.quick_filter
        } else {
            ObserveQuickFilter::All
        };
        let graph = Arc::new(filters::apply(
            graph,
            &self.observe.settings.observe.visibility,
            &self.observe.settings.observe.custom_file_categories,
            quick_filter,
            &self.observe.settings.observe.hidden_nodes,
            self.observe.force_visible_path.as_deref(),
        ));
        self.observe.graph_cache = Some(ObserveGraphCache {
            key: cache_key,
            graph: Arc::clone(&graph),
        });
        graph
    }

    fn observe_graph_cache_key(
        &self,
        snapshot: &observatory_domain::ProjectSnapshot,
    ) -> u64 {
        let mut hasher = DefaultHasher::new();
        snapshot.root.hash(&mut hasher);
        snapshot.captured_at.hash(&mut hasher);
        std::mem::discriminant(&self.observe.settings.observe.view).hash(&mut hasher);
        self.observe.focus_path.hash(&mut hasher);
        self.observe.search.hash(&mut hasher);
        self.selected_file.hash(&mut hasher);
        self.observe.settings.observe.layers_shown.hash(&mut hasher);
        self.observe.settings.observe.show_low_confidence.hash(&mut hasher);
        format!(
            "{:?}{:?}{:?}{:?}",
            self.observe.settings.observe.quick_filter,
            self.observe.settings.observe.visibility,
            self.observe.settings.observe.custom_file_categories,
            self.observe.settings.observe.hidden_nodes,
        )
        .hash(&mut hasher);
        self.observe.force_visible_path.hash(&mut hasher);
        for path in &self.observe.expanded_directories {
            path.hash(&mut hasher);
        }
        hasher.finish()
    }

    fn persist_observe_settings(&mut self, rescan: bool) {
        let Some(root) = self.root.as_ref() else {
            return;
        };
        match save_project_settings(root, &self.observe.settings) {
            Ok(()) => {
                self.observe.message = Some("Project-specific Observe settings saved".to_owned());
                if rescan {
                    self.request_scan();
                }
            }
            Err(error) => {
                self.observe.message = Some(format!("Could not save project settings: {error}"));
                self.status = "Project settings were not saved".to_owned();
            }
        }
    }
}
