use std::{
    collections::{BTreeSet, HashMap},
    hash::{Hash, Hasher},
    path::PathBuf,
    sync::Arc,
};

use eframe::egui::Vec2;

use super::{
    ExpansionJob, ObserveGraphCache, ObserveLayoutCache, ObserveSelection, ObserveState,
    VisualGraph,
};

pub(crate) struct ObservePopout {
    pub node_ids: BTreeSet<String>,
    pub locked_to_selection: bool,
    expanded_directories: BTreeSet<PathBuf>,
    selection: Option<ObserveSelection>,
    multi_selected_node_ids: BTreeSet<String>,
    pan: Vec2,
    zoom: f32,
    fit_requested: bool,
    branch_offsets: HashMap<String, Vec2>,
    pending_center_branch: Option<PathBuf>,
    selected_roots: Option<BTreeSet<PathBuf>>,
    projection_cache: Option<ObserveGraphCache>,
    graph_cache: Option<ObserveGraphCache>,
    layout_cache: Option<ObserveLayoutCache>,
    expansion_job: Option<ExpansionJob>,
}

impl ObservePopout {
    #[must_use]
    pub fn new(
        node_ids: BTreeSet<String>,
        expanded_directories: BTreeSet<PathBuf>,
        selection: Option<ObserveSelection>,
        multi_selected_node_ids: BTreeSet<String>,
    ) -> Self {
        Self {
            node_ids,
            locked_to_selection: true,
            expanded_directories,
            selection,
            multi_selected_node_ids,
            pan: Vec2::new(28.0, 36.0),
            zoom: 1.0,
            fit_requested: true,
            branch_offsets: HashMap::new(),
            pending_center_branch: None,
            selected_roots: None,
            projection_cache: None,
            graph_cache: None,
            layout_cache: None,
            expansion_job: None,
        }
    }

    pub fn selected_roots(&mut self, graph: &VisualGraph) -> BTreeSet<PathBuf> {
        self.selected_roots
            .get_or_insert_with(|| graph.selected_directory_paths(&self.node_ids))
            .clone()
    }

    pub fn projected_graph(
        &mut self,
        full_graph: &Arc<VisualGraph>,
        topology: bool,
    ) -> Arc<VisualGraph> {
        if !self.locked_to_selection {
            return Arc::clone(full_graph);
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        full_graph.revision.hash(&mut hasher);
        topology.hash(&mut hasher);
        for node_id in &self.node_ids {
            node_id.hash(&mut hasher);
        }
        let key = hasher.finish();
        if let Some(cache) = self
            .projection_cache
            .as_ref()
            .filter(|cache| cache.key == key)
        {
            return Arc::clone(&cache.graph);
        }
        let graph = Arc::new(if topology {
            full_graph.selected_topology_subgraph(&self.node_ids)
        } else {
            full_graph.selected_subgraph(&self.node_ids)
        });
        self.projection_cache = Some(ObserveGraphCache {
            key,
            graph: Arc::clone(&graph),
        });
        graph
    }

    pub fn swap_view_state(&mut self, state: &mut ObserveState) {
        std::mem::swap(&mut self.pan, &mut state.pan);
        std::mem::swap(&mut self.zoom, &mut state.zoom);
        std::mem::swap(&mut self.fit_requested, &mut state.fit_requested);
        std::mem::swap(&mut self.branch_offsets, &mut state.branch_offsets);
        std::mem::swap(
            &mut self.pending_center_branch,
            &mut state.pending_center_branch,
        );
        std::mem::swap(&mut self.graph_cache, &mut state.graph_cache);
        std::mem::swap(&mut self.layout_cache, &mut state.layout_cache);
        std::mem::swap(&mut self.expansion_job, &mut state.expansion_job);
        std::mem::swap(
            &mut self.expanded_directories,
            &mut state.expanded_directories,
        );
        std::mem::swap(&mut self.selection, &mut state.selection);
        std::mem::swap(
            &mut self.multi_selected_node_ids,
            &mut state.multi_selected_node_ids,
        );
    }
}

