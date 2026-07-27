use std::collections::HashMap;

use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use observatory_project_state::ObserveColors;

use super::{
    hidden_nodes,
    layout::{self, CanvasLayout, NodeGeometry},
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
    let width = ui.available_width().max(1.0);
    let canvas_layout = layout::build(
        width,
        graph,
        &state.settings.observe.custom_file_categories,
        &state.settings.observe.depth_appearances,
    );
    if state.fit_requested {
        fit_layout_to_width(width, &canvas_layout, state);
        state.fit_requested = false;
    }
    let height = desired_canvas_height(&canvas_layout, state.zoom);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, Color32::from_rgb(16, 19, 24));

    if response.dragged() {
        state.pan += ui.input(|input| input.pointer.delta());
    }
    paint_depth_bands(ui, &painter, rect, state, &canvas_layout);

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
        paint_node(ui, &painter, rect, state, colors, node, geometry);
    }
}

fn paint_depth_bands(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    canvas_rect: Rect,
    state: &mut ObserveState,
    canvas_layout: &CanvasLayout,
) {
    for (index, band) in canvas_layout.bands.iter().enumerate() {
        let rect = transform_rect(canvas_rect, state, band.rect);
        let band_response = ui.interact(
            rect,
            ui.make_persistent_id(("observe-depth-band", band.section_id.as_deref(), band.depth)),
            Sense::click(),
        );
        let base = band.color.map_or_else(
            || {
                if index % 2 == 0 {
                    Color32::from_rgb(145, 155, 173)
                } else {
                    Color32::from_rgb(91, 168, 255)
                }
            },
            palette::rgb_color,
        );
        let selected = matches!(
            state.selection.as_ref(),
            Some(ObserveSelection::Depth { depth, folder_path, .. })
                if *depth == band.depth && folder_path == &band.folder_path
        );
        painter.rect_filled(rect, 9.0, base.gamma_multiply(if selected { 0.16 } else { 0.07 }));
        painter.rect_stroke(
            rect,
            9.0,
            Stroke::new(
                if selected { 2.0_f32 } else { 1.0_f32 },
                if selected {
                    Color32::WHITE
                } else {
                    base.gamma_multiply(0.60)
                },
            ),
            StrokeKind::Inside,
        );
        if band.terminal {
            painter.rect_stroke(
                rect.expand(4.0 * state.zoom),
                11.0,
                Stroke::new(2.2_f32, base.gamma_multiply(0.48)),
                StrokeKind::Inside,
            );
            painter.rect_stroke(
                rect.expand(8.0 * state.zoom),
                13.0,
                Stroke::new(1.0_f32, base.gamma_multiply(0.24)),
                StrokeKind::Inside,
            );
        }
        let header_painter = painter.with_clip_rect(rect.shrink(5.0 * state.zoom));
        let mut top = rect.top() + 8.0 * state.zoom;
        for line in &band.label_lines {
            header_painter.text(
                Pos2::new(rect.left() + 12.0 * state.zoom, top),
                Align2::LEFT_TOP,
                line,
                FontId::proportional(11.5 * state.zoom.clamp(0.8, 1.2)),
                base,
            );
            top += 15.0 * state.zoom;
        }
        for line in &band.description_lines {
            header_painter.text(
                Pos2::new(rect.left() + 12.0 * state.zoom, top),
                Align2::LEFT_TOP,
                line,
                FontId::proportional(10.5 * state.zoom.clamp(0.8, 1.2)),
                MUTED,
            );
            top += 14.0 * state.zoom;
        }
        if band.terminal {
            header_painter.text(
                rect.right_top() + Vec2::new(-12.0 * state.zoom, 34.0 * state.zoom),
                Align2::RIGHT_TOP,
                "LEAF DEPTH",
                FontId::proportional(9.5 * state.zoom.clamp(0.8, 1.2)),
                base,
            );
        }

        let close_clicked = if band.collapsible_path.is_some() {
            let size = (22.0 * state.zoom).clamp(18.0, 28.0);
            let close_rect = Rect::from_min_size(
                Pos2::new(
                    rect.right() - size - 7.0 * state.zoom,
                    rect.top() + 7.0 * state.zoom,
                ),
                Vec2::splat(size),
            );
            ui.put(close_rect, egui::Button::new("×").small())
                .on_hover_text("Close this depth branch")
                .clicked()
        } else {
            false
        };
        if close_clicked {
            if let Some(path) = band.collapsible_path.as_deref() {
                state.collapse_directory(path);
                state.selection = Some(ObserveSelection::Directory(path.to_path_buf()));
                ui.ctx().request_repaint();
            }
        } else if band_response.clicked() {
            state.selection = Some(ObserveSelection::Depth {
                depth: band.depth,
                folder_path: band.folder_path.clone(),
                default_name: band.default_name.clone(),
            });
        }
    }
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

fn paint_node(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    canvas_rect: Rect,
    state: &mut ObserveState,
    colors: &ObserveColors,
    node: &VisualNode,
    geometry: &NodeGeometry,
) {
    let node_rect = transform_rect(canvas_rect, state, geometry.rect);
    let selected = selection_matches(state.selection.as_ref(), node);
    let category_color = palette::node_color(
        node,
        colors,
        &state.settings.observe.custom_file_categories,
    );
    let fill = category_color.gamma_multiply(if selected { 0.30 } else { 0.17 });
    let stroke_color = if selected {
        Color32::WHITE
    } else {
        category_color
    };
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

    let expanded = node.path.as_deref().is_some_and(|path| {
        state.expanded_directories.contains(path)
    });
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
    let text_scale = state.zoom;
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
            FontId::proportional(13.0 * text_scale),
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
            FontId::proportional(10.5 * text_scale),
            MUTED,
        );
        top += 13.0 * state.zoom;
    }
    text_painter.text(
        node_rect.right_bottom() - Vec2::new(7.0, 5.0),
        Align2::RIGHT_BOTTOM,
        format!("{:.0}%", node.confidence.score() * 100.0),
        FontId::proportional(9.5 * text_scale),
        confidence_color(node.confidence),
    );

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
        Pos2::new(hide_rect.left() - 2.0 * state.zoom, hide_rect.bottom() + 2.0 * state.zoom),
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
    let hide_response = ui
        .put(hide_rect, egui::Button::new("×").small())
        .on_hover_text("Hide this node immediately");
    if hide_response.clicked() {
        hidden_nodes::hide(state, node);
        if let Some(path) = node.path.as_deref() {
            state.collapse_directory(path);
        }
        ui.ctx().request_repaint();
        return;
    }

    let double_clicked = left_response.double_clicked() || lower_response.double_clicked();
    let clicked = left_response.clicked() || lower_response.clicked();
    if double_clicked && node.kind == VisualNodeKind::File {
        state.pending_open_file = node.path.clone();
    } else if clicked {
        state.selection = match node.kind {
            VisualNodeKind::Project | VisualNodeKind::Directory => {
                select_directory(state, node)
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
        };
    }
}

fn select_directory(
    state: &mut ObserveState,
    node: &VisualNode,
) -> Option<ObserveSelection> {
    let path = node.path.clone()?;
    if node.expandable {
        state.toggle_directory(&path);
    }
    Some(ObserveSelection::Directory(path))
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

fn transform_rect(canvas_rect: Rect, state: &ObserveState, logical: Rect) -> Rect {
    let minimum = canvas_rect.min
        + state.pan
        + Vec2::new(logical.min.x, logical.min.y) * state.zoom;
    let maximum = canvas_rect.min
        + state.pan
        + Vec2::new(logical.max.x, logical.max.y) * state.zoom;
    Rect::from_min_max(minimum, maximum)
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
        Some(ObserveSelection::PathFile(path)) => node.path.as_ref() == Some(path),
        Some(ObserveSelection::Symbol(id)) => node.symbol_id.as_ref() == Some(id),
        Some(ObserveSelection::UnresolvedReference(id)) => node.id == format!("unresolved:{id}"),
        Some(
            ObserveSelection::Reference(_)
            | ObserveSelection::Depth { .. },
        )
        | None => false,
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
