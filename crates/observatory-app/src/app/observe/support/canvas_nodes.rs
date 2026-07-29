use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use observatory_project_state::ObserveColors;

use super::{
    canvas::{confidence_color, transform_rect},
    hidden_nodes,
    layout::NodeGeometry,
    model::{ObserveSelection, ObserveState, VisualNode, VisualNodeKind},
    palette,
};
use crate::theme::MUTED;

pub(crate) fn paint(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    canvas_rect: Rect,
    state: &mut ObserveState,
    colors: &ObserveColors,
    node: &VisualNode,
    geometry: &NodeGeometry,
) {
    let node_rect = transform_rect(canvas_rect, state, geometry.rect);
    let selected = selection_matches(state.selection.as_ref(), node)
        || state.multi_selected_node_ids.contains(&node.id);
    let category_color = palette::node_color(
        node,
        colors,
        &state.settings.observe.custom_file_categories,
    );
    painter.rect_filled(
        node_rect,
        7.0,
        category_color.gamma_multiply(if selected { 0.30 } else { 0.17 }),
    );
    painter.rect_stroke(
        node_rect,
        7.0,
        Stroke::new(
            if selected { 2.0_f32 } else { 1.35_f32 },
            if selected { Color32::WHITE } else { category_color },
        ),
        StrokeKind::Inside,
    );
    paint_text(painter, node_rect, state, node, geometry);

    let hide_size = (21.0 * state.zoom).clamp(17.0, 26.0);
    let hide_rect = Rect::from_min_size(
        Pos2::new(
            node_rect.right() - hide_size - 5.0 * state.zoom,
            node_rect.top() + 5.0 * state.zoom,
        ),
        Vec2::splat(hide_size),
    );
    let left_click_rect = Rect::from_min_max(
        node_rect.min,
        Pos2::new(hide_rect.left() - 2.0 * state.zoom, node_rect.bottom()),
    );
    let lower_right_click_rect = Rect::from_min_max(
        Pos2::new(
            hide_rect.left() - 2.0 * state.zoom,
            hide_rect.bottom() + 2.0 * state.zoom,
        ),
        node_rect.max,
    );
    let left_response = ui.interact(
        left_click_rect,
        ui.make_persistent_id(("observe-node-main", &node.id)),
        Sense::click(),
    );
    let lower_response = ui.interact(
        lower_right_click_rect,
        ui.make_persistent_id(("observe-node-lower", &node.id)),
        Sense::click(),
    );
    if ui
        .put(hide_rect, egui::Button::new("×").small())
        .on_hover_text("Hide this node immediately")
        .clicked()
    {
        hidden_nodes::hide(state, node);
        state.multi_selected_node_ids.remove(&node.id);
        if let Some(path) = node.path.as_deref() {
            state.collapse_directory(path);
        }
        ui.ctx().request_repaint();
        return;
    }

    let double_clicked = left_response.double_clicked() || lower_response.double_clicked();
    let clicked = left_response.clicked() || lower_response.clicked();
    let control_down = ui.input(|input| input.modifiers.ctrl);
    if clicked && control_down {
        state.toggle_multi_selection(&node.id);
        state.selection = selection_for_node(node);
        ui.ctx().request_repaint();
    } else if double_clicked && node.kind == VisualNodeKind::File {
        state.clear_multi_selection();
        state.pending_open_file = node.path.clone();
    } else if clicked {
        state.clear_multi_selection();
        state.selection = if matches!(
            node.kind,
            VisualNodeKind::Project | VisualNodeKind::Directory
        ) {
            select_directory(state, node)
        } else {
            selection_for_node(node)
        };
    }
}

fn paint_text(
    painter: &egui::Painter,
    node_rect: Rect,
    state: &ObserveState,
    node: &VisualNode,
    geometry: &NodeGeometry,
) {
    let expanded = node
        .path
        .as_deref()
        .is_some_and(|path| state.expanded_directories.contains(path));
    let icon = match node.kind {
        VisualNodeKind::Project | VisualNodeKind::Directory if node.expandable && expanded => "▾",
        VisualNodeKind::Project | VisualNodeKind::Directory if node.expandable => "▸",
        VisualNodeKind::Project => "◆",
        VisualNodeKind::Directory => "□",
        VisualNodeKind::File => "▤",
        VisualNodeKind::Container => "◇",
        VisualNodeKind::Symbol => "ƒ",
        VisualNodeKind::Unresolved => "?",
    };
    let text_painter = painter.with_clip_rect(node_rect.shrink(5.0 * state.zoom));
    let left = node_rect.left() + 10.0 * state.zoom;
    let mut top = node_rect.top() + 9.0 * state.zoom;
    for (index, line) in geometry.label_lines.iter().enumerate() {
        let text = if index == 0 {
            format!("{icon}  {line}")
        } else {
            format!("   {line}")
        };
        text_painter.text(
            Pos2::new(left, top),
            Align2::LEFT_TOP,
            text,
            FontId::proportional(13.0 * state.zoom),
            Color32::WHITE,
        );
        top += 16.0 * state.zoom;
    }
    top += 3.0 * state.zoom;
    for line in &geometry.detail_lines {
        text_painter.text(
            Pos2::new(left, top),
            Align2::LEFT_TOP,
            line,
            FontId::proportional(10.5 * state.zoom),
            MUTED,
        );
        top += 13.0 * state.zoom;
    }
    text_painter.text(
        node_rect.right_bottom() - Vec2::new(7.0, 5.0),
        Align2::RIGHT_BOTTOM,
        format!("{:.0}%", node.confidence.score() * 100.0),
        FontId::proportional(9.5 * state.zoom),
        confidence_color(node.confidence),
    );
}

fn select_directory(state: &mut ObserveState, node: &VisualNode) -> Option<ObserveSelection> {
    let path = node.path.clone()?;
    if node.expandable {
        state.toggle_directory(&path);
    }
    Some(ObserveSelection::Directory(path))
}

fn selection_for_node(node: &VisualNode) -> Option<ObserveSelection> {
    match node.kind {
        VisualNodeKind::Project | VisualNodeKind::Directory => {
            node.path.clone().map(ObserveSelection::Directory)
        }
        VisualNodeKind::File => node.file_id.clone().map_or_else(
            || node.path.clone().map(ObserveSelection::PathFile),
            |file_id| Some(ObserveSelection::File(file_id)),
        ),
        VisualNodeKind::Container | VisualNodeKind::Symbol => {
            node.symbol_id.clone().map(ObserveSelection::Symbol)
        }
        VisualNodeKind::Unresolved => node
            .id
            .strip_prefix("unresolved:")
            .map(|id| ObserveSelection::UnresolvedReference(id.to_owned())),
    }
}

fn selection_matches(selection: Option<&ObserveSelection>, node: &VisualNode) -> bool {
    match selection {
        Some(ObserveSelection::Directory(path)) => node.path.as_ref() == Some(path),
        Some(ObserveSelection::File(id)) => node.file_id.as_ref() == Some(id),
        Some(ObserveSelection::PathFile(path)) => node.path.as_ref() == Some(path),
        Some(ObserveSelection::Symbol(id)) => node.symbol_id.as_ref() == Some(id),
        Some(ObserveSelection::UnresolvedReference(id)) => node.id == format!("unresolved:{id}"),
        Some(ObserveSelection::Reference(_) | ObserveSelection::Depth { .. }) | None => false,
    }
}
