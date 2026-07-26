use std::collections::HashMap;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use observatory_project_state::ObserveColors;

use super::{
    model::{ObserveSelection, ObserveState, VisualGraph, VisualNode, VisualNodeKind},
    palette,
};
use crate::theme::{ACCENT, GOOD, MUTED, WARNING};

pub(crate) fn show(
    ui: &mut egui::Ui,
    graph: &VisualGraph,
    state: &mut ObserveState,
    colors: &ObserveColors,
) {
    let available = ui.available_size();
    let size = Vec2::new(available.x.max(1.0), available.y.max(1.0));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, Color32::from_rgb(16, 19, 24));

    if state.fit_requested {
        fit_graph(rect, graph, state);
        state.fit_requested = false;
    }

    if response.dragged() {
        state.pan += ui.input(|input| input.pointer.delta());
    }
    if response.hovered() {
        let scroll = ui.input(|input| input.raw_scroll_delta.y);
        if scroll.abs() > f32::EPSILON {
            let old_zoom = state.zoom;
            state.zoom = (state.zoom * (1.0 + scroll * 0.0015)).clamp(0.45, 2.2);
            if let Some(pointer) = ui.input(|input| input.pointer.hover_pos()) {
                let local = pointer - rect.min - state.pan;
                state.pan += local * (1.0 - state.zoom / old_zoom);
            }
        }
    }

    let positions = graph
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node_center(rect, state, node)))
        .collect::<HashMap<_, _>>();

    if state.settings.observe.show_connections {
        let pointer = ui.input(|input| input.pointer.hover_pos());
        let primary_clicked = ui.input(|input| input.pointer.primary_clicked());
        let mut selected_edge = None;
        for edge in &graph.edges {
            let (Some(from), Some(to)) =
                (positions.get(edge.from.as_str()), positions.get(edge.to.as_str()))
            else {
                continue;
            };
            let color = confidence_color(edge.confidence);
            painter.line_segment(
                [*from, *to],
                Stroke::new(1.5_f32, color.gamma_multiply(0.78)),
            );
            paint_arrow_head(&painter, *from, *to, color.gamma_multiply(0.78));
            let middle = Pos2::new((from.x + to.x) * 0.5, (from.y + to.y) * 0.5);
            if edge.id.is_some() {
                painter.text(
                    middle,
                    Align2::CENTER_CENTER,
                    format!(
                        "{} · {:.0}%",
                        truncate(&edge.label, 14),
                        edge.confidence.score() * 100.0,
                    ),
                    FontId::proportional(10.0),
                    color,
                );
            }
            if primary_clicked
                && edge.id.is_some()
                && pointer.is_some_and(|pointer| distance_to_segment(pointer, *from, *to) <= 7.0)
            {
                selected_edge = edge.id.clone();
            }
        }
        if let Some(edge_id) = selected_edge {
            state.selection = Some(ObserveSelection::Reference(edge_id));
        }
    }

    for node in &graph.nodes {
        let Some(center) = positions.get(node.id.as_str()).copied() else {
            continue;
        };
        let width = 206.0 * state.zoom;
        let height = 62.0 * state.zoom;
        let node_rect = Rect::from_center_size(center, Vec2::new(width, height));
        let selected = selection_matches(state.selection.as_ref(), node);
        let category_color = palette::node_color(node, colors);
        let fill = category_color.gamma_multiply(if selected { 0.30 } else { 0.17 });
        let stroke_color = if selected { Color32::WHITE } else { category_color };
        painter.rect_filled(node_rect, 7.0, fill);
        painter.rect_stroke(
            node_rect,
            7.0,
            Stroke::new(
                if selected { 2.0_f32 } else { 1.35_f32 },
                stroke_color,
            ),
            StrokeKind::Inside,
        );
        let icon = match node.kind {
            VisualNodeKind::Project => "◆",
            VisualNodeKind::Directory => "▣",
            VisualNodeKind::File => "▤",
            VisualNodeKind::Container => "◇",
            VisualNodeKind::Symbol => "ƒ",
            VisualNodeKind::Unresolved => "?",
        };
        let text_scale = state.zoom.clamp(0.72, 1.25);
        painter.text(
            Pos2::new(
                node_rect.left() + 10.0 * state.zoom,
                node_rect.center().y - 10.0 * state.zoom,
            ),
            Align2::LEFT_CENTER,
            format!("{icon}  {}", truncate(&node.label, 28)),
            FontId::proportional(13.0 * text_scale),
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(
                node_rect.left() + 10.0 * state.zoom,
                node_rect.center().y + 11.0 * state.zoom,
            ),
            Align2::LEFT_CENTER,
            truncate(&node.detail, 31),
            FontId::proportional(10.5 * text_scale),
            MUTED,
        );
        painter.text(
            node_rect.right_bottom() - Vec2::new(7.0, 5.0),
            Align2::RIGHT_BOTTOM,
            format!("{:.0}%", node.confidence.score() * 100.0),
            FontId::proportional(9.5 * text_scale),
            confidence_color(node.confidence),
        );

        let node_response = ui.interact(
            node_rect,
            ui.make_persistent_id(("observe-node", &node.id)),
            Sense::click(),
        );
        if node_response.double_clicked() && node.kind == VisualNodeKind::File {
            state.pending_open_file = node.file_id.clone();
        } else if node_response.clicked() {
            state.selection = match node.kind {
                VisualNodeKind::Project | VisualNodeKind::Directory => {
                    select_directory(state, node.path.clone())
                }
                VisualNodeKind::File => node.file_id.clone().map(ObserveSelection::File),
                VisualNodeKind::Container | VisualNodeKind::Symbol => {
                    node.symbol_id.clone().map(ObserveSelection::Symbol)
                }
                VisualNodeKind::Unresolved => node
                    .id
                    .strip_prefix("unresolved:")
                    .map(|id| ObserveSelection::UnresolvedReference(id.to_owned())),
            };
        }
    }

    painter.text(
        rect.left_bottom() + Vec2::new(12.0, -12.0),
        Align2::LEFT_BOTTOM,
        if state.settings.observe.show_connections {
            "Drag to pan · wheel to zoom · click to select · double-click files to edit"
        } else {
            "Drag to pan · wheel to zoom · click to select · connecting lines hidden"
        },
        FontId::proportional(11.0),
        MUTED,
    );
}


fn select_directory(
    state: &mut ObserveState,
    path: Option<std::path::PathBuf>,
) -> Option<ObserveSelection> {
    let path = path?;
    if state.settings.observe.progressive_tree {
        let relative_depth = path
            .strip_prefix(&state.focus_path)
            .map_or(0, |relative| relative.components().count());
        state.settings.observe.depth =
            next_progressive_depth(state.settings.observe.depth, relative_depth);
        state.settings_dirty = true;
        state.reset_camera();
    } else {
        state.focus_path = path.clone();
        state.reset_camera();
    }
    Some(ObserveSelection::Directory(path))
}

fn next_progressive_depth(current_depth: usize, selected_relative_depth: usize) -> usize {
    current_depth
        .max(selected_relative_depth.saturating_add(2))
        .min(64)
}

#[cfg(test)]
mod tests {
    use super::next_progressive_depth;

    #[test]
    fn progressive_clicks_reveal_exactly_the_next_level() {
        assert_eq!(next_progressive_depth(1, 0), 2);
        assert_eq!(next_progressive_depth(2, 1), 3);
        assert_eq!(next_progressive_depth(5, 1), 5);
    }
}

fn paint_arrow_head(painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32) {
    let direction = to - from;
    if direction.length_sq() <= f32::EPSILON {
        return;
    }
    let direction = direction.normalized();
    let tip = to - direction * 31.0;
    let perpendicular = Vec2::new(-direction.y, direction.x);
    let back = tip - direction * 9.0;
    painter.line_segment(
        [tip, back + perpendicular * 5.0],
        Stroke::new(1.5_f32, color),
    );
    painter.line_segment(
        [tip, back - perpendicular * 5.0],
        Stroke::new(1.5_f32, color),
    );
}

fn node_center(rect: Rect, state: &ObserveState, node: &VisualNode) -> Pos2 {
    rect.min + state.pan + Vec2::new(node.x, node.y) * state.zoom
}

fn confidence_color(confidence: observatory_domain::Confidence) -> Color32 {
    match confidence {
        observatory_domain::Confidence::Low => WARNING,
        observatory_domain::Confidence::Medium => Color32::from_rgb(206, 185, 104),
        observatory_domain::Confidence::High => GOOD,
        observatory_domain::Confidence::Exact => ACCENT,
    }
}

fn selection_matches(selection: Option<&ObserveSelection>, node: &VisualNode) -> bool {
    match selection {
        Some(ObserveSelection::Directory(path)) => node.path.as_ref() == Some(path),
        Some(ObserveSelection::File(id)) => node.file_id.as_ref() == Some(id),
        Some(ObserveSelection::Symbol(id)) => node.symbol_id.as_ref() == Some(id),
        Some(ObserveSelection::UnresolvedReference(id)) => node.id == format!("unresolved:{id}"),
        Some(ObserveSelection::Reference(_)) | None => false,
    }
}

fn truncate(value: &str, maximum: usize) -> String {
    if value.chars().count() <= maximum {
        return value.to_owned();
    }
    let mut text = value.chars().take(maximum.saturating_sub(1)).collect::<String>();
    text.push('…');
    text
}

fn distance_to_segment(point: Pos2, start: Pos2, end: Pos2) -> f32 {
    let segment = end - start;
    let length_squared = segment.length_sq();
    if length_squared <= f32::EPSILON {
        return point.distance(start);
    }
    let projection = ((point - start).dot(segment) / length_squared).clamp(0.0, 1.0);
    point.distance(start + segment * projection)
}

fn fit_graph(rect: Rect, graph: &VisualGraph, state: &mut ObserveState) {
    let Some(first) = graph.nodes.first() else {
        state.pan = Vec2::new(24.0, 24.0);
        state.zoom = 1.0;
        return;
    };
    let mut min_x = first.x - 103.0;
    let mut max_x = first.x + 103.0;
    let mut min_y = first.y - 31.0;
    let mut max_y = first.y + 31.0;
    for node in graph.nodes.iter().skip(1) {
        min_x = min_x.min(node.x - 103.0);
        max_x = max_x.max(node.x + 103.0);
        min_y = min_y.min(node.y - 31.0);
        max_y = max_y.max(node.y + 31.0);
    }
    let margin = 28.0;
    let graph_width = (max_x - min_x).max(1.0);
    let graph_height = (max_y - min_y).max(1.0);
    let zoom_x = (rect.width() - margin * 2.0) / graph_width;
    let zoom_y = (rect.height() - margin * 2.0) / graph_height;
    state.zoom = zoom_x.min(zoom_y).clamp(0.45, 1.35);
    state.pan = Vec2::new(margin - min_x * state.zoom, margin - min_y * state.zoom);
}
