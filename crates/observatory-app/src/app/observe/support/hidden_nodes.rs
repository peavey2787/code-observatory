use observatory_project_state::HiddenObserveNode;

use super::model::{ObserveState, VisualNode, VisualNodeKind};

pub(crate) fn hide(state: &mut ObserveState, node: &VisualNode) {
    let hide_descendants = matches!(
        node.kind,
        VisualNodeKind::Project | VisualNodeKind::Directory
    );
    let already_hidden = state
        .settings
        .observe
        .hidden_nodes
        .iter()
        .any(|hidden| {
            hidden.id == node.id || (hidden.path.is_some() && hidden.path == node.path)
        });
    if !already_hidden {
        state.settings.observe.hidden_nodes.push(HiddenObserveNode {
            id: node.id.clone(),
            label: node.label.clone(),
            path: node.path.clone(),
            hide_descendants,
        });
        state.settings_dirty = true;
    }
    state.selection = None;
}
