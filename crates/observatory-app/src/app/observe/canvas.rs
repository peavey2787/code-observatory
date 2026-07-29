use std::collections::HashMap;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use observatory_project_state::ObserveColors;

use super::{
    canvas_bands, canvas_nodes,
    layout::{self, CanvasLayout},
    model::{ObserveSelection, ObserveState, VisualGraph},
};
use crate::theme::{ACCENT, GOOD, WARNING};

pub(crate) fn show(
    ui: &mut egui::Ui,
    graph: &VisualGraph,
    state: &mut ObserveState,
    colors: &ObserveColors,
) {
    let width = ui.available_width().max(1.0);
    let canvas_layout = layout::build(
        width,
        graph,
        &state.settings.observe.custom_file_categories,
        &state.settings.observe.depth_appearances,
        &state.branch_offsets,
    );
    if state.fit_requested {
        fit_layout_to_width(width, &canvas_layout, state);
        state.fit_requested = false;
    }
    let height = desired_canvas_height(&canvas_layout, state.zoom);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
    let visible_rect = rect.intersect(ui.clip_rect());
    center_pending_branch(rect, visible_rect, state, &canvas_layout);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, Color32::from_rgb(16, 19, 24));

    if response.dragged() && !pointer_over_interactive(ui, rect, state, &canvas_layout) {
        state.pan += ui.input(|input| input.pointer.delta());
        state.fit_requested = false;
    }
    canvas_bands::paint(ui, &painter, rect, state, &canvas_layout);

    let positions = graph
        .nodes
        .iter()
        .filter_map(|node| {
            canvas_layout.nodes.get(&node.id).map(|geometry| {
                (
                    node.id.as_str(),
                    transform_rect(rect, state, geometry.rect).center(),
                )
            })
        })
        .collect::<HashMap<_, _>>();

    if state.settings.observe.show_connections {
        paint_connections(ui, &painter, graph, state, &positions);
    }

    for node in &graph.nodes {
        let Some(geometry) = canvas_layout.nodes.get(&node.id) else {
            continue;
        };
        canvas_nodes::paint(ui, &painter, rect, state, colors, node, geometry);
    }
}

fn pointer_over_interactive(
    ui: &egui::Ui,
    canvas_rect: Rect,
    state: &ObserveState,
    layout: &CanvasLayout,
) -> bool {
    let Some(pointer) = ui.input(|input| input.pointer.hover_pos()) else {
        return false;
    };
    layout.bands.iter().any(|band| {
        let rect = transform_rect(canvas_rect, state, band.rect);
        pointer.y <= rect.top() + band.header_height * state.zoom && rect.contains(pointer)
    }) || layout.nodes.values().any(|geometry| {
        transform_rect(canvas_rect, state, geometry.rect).contains(pointer)
    })
}

fn center_pending_branch(
    canvas_rect: Rect,
    visible_rect: Rect,
    state: &mut ObserveState,
    layout: &CanvasLayout,
) {
    let Some(path) = state.pending_center_branch.as_deref() else {
        return;
    };
    let Some(band) = layout
        .bands
        .iter()
        .find(|band| band.collapsible_path.as_deref() == Some(path))
    else {
        return;
    };
    let target = Pos2::new(band.rect.center().x, band.rect.top());
    let view_center = if visible_rect.width() > 0.0 && visible_rect.height() > 0.0 {
        visible_rect.center()
    } else {
        canvas_rect.center()
    };
    state.pan = view_center - canvas_rect.min - target.to_vec2() * state.zoom;
    state.pending_center_branch = None;
    state.fit_requested = false;
}

fn paint_connections(
    ui: &egui::Ui,
    painter: &egui::Painter,
    graph: &VisualGraph,
    state: &mut ObserveState,
    positions: &HashMap<&str, Pos2>,
) {
    let pointer = ui.input(|input| input.pointer.hover_pos());
    let primary_clicked = ui.input(|input| input.pointer.primary_clicked());
    let mut selected_edge = None;
    for edge in &graph.edges {
        let (Some(from), Some(to)) = (
            positions.get(edge.from.as_str()),
            positions.get(edge.to.as_str()),
        ) else {
            continue;
        };
        let color = confidence_color(edge.confidence);
        painter.line_segment(
            [*from, *to],
            Stroke::new(1.5_f32, color.gamma_multiply(0.78)),
        );
        paint_arrow_head(painter, *from, *to, color.gamma_multiply(0.78));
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

pub(super) fn transform_rect(canvas_rect: Rect, state: &ObserveState, logical: Rect) -> Rect {
    let minimum = canvas_rect.min
        + state.pan
        + Vec2::new(logical.min.x, logical.min.y) * state.zoom;
    let maximum = canvas_rect.min
        + state.pan
        + Vec2::new(logical.max.x, logical.max.y) * state.zoom;
    Rect::from_min_max(minimum, maximum)
}

pub(super) fn confidence_color(confidence: observatory_domain::Confidence) -> Color32 {
    match confidence {
        observatory_domain::Confidence::Low => WARNING,
        observatory_domain::Confidence::Medium => Color32::from_rgb(206, 185, 104),
        observatory_domain::Confidence::High => GOOD,
        observatory_domain::Confidence::Exact => ACCENT,
    }
}

fn truncate(value: &str, maximum: usize) -> String {
    if value.chars().count() <= maximum {
        return value.to_owned();
    }
    let mut text = value
        .chars()
        .take(maximum.saturating_sub(1))
        .collect::<String>();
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

fn desired_canvas_height(canvas_layout: &CanvasLayout, zoom: f32) -> f32 {
    (canvas_layout.bounds.height() * zoom + 40.0).max(420.0)
}

fn fit_layout_to_width(width: f32, canvas_layout: &CanvasLayout, state: &mut ObserveState) {
    let margin = 20.0_f32;
    let graph_width = canvas_layout.bounds.width().max(1.0);
    state.zoom = ((width - margin * 2.0) / graph_width).clamp(0.45, 1.35);
    state.pan = Vec2::new(
        margin - canvas_layout.bounds.min.x * state.zoom,
        margin - canvas_layout.bounds.min.y * state.zoom,
    );
}

#[cfg(test)]
#[path = "support/canvas_tests.rs"]
mod tests;
