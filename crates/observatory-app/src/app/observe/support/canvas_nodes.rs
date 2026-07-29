use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use observatory_domain::AuditScope;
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
    let inspect_scope = inspect_scope(node);
    let inspect_rect = inspect_scope.as_ref().map(|_| {
        let width = (88.0 * state.zoom).clamp(72.0, 112.0);
        let height = (24.0 * state.zoom).clamp(20.0, 30.0);
        Rect::from_center_size(
            Pos2::new(
                node_rect.center().x,
                node_rect.bottom() - height * 0.5 - 5.0 * state.zoom,
            ),
            Vec2::new(width, height),
        )
    });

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
    if let (Some(scope), Some(rect)) = (inspect_scope, inspect_rect) {
        if ui
            .put(rect, egui::Button::new("Inspect").small())
            .on_hover_text("Open layered metrics and evidence for this item")
            .clicked()
        {
            state.pending_inspect = Some(scope);
            ui.ctx().request_repaint();
            return;
        }
    }

    let responses = interaction_rects(node_rect, hide_rect, inspect_rect)
        .into_iter()
        .enumerate()
        .map(|(index, rect)| {
            ui.interact(
                rect,
                ui.make_persistent_id((
                    if index == 0 {
                        "observe-node-main"
                    } else {
                        "observe-node-lower"
                    },
                    &node.id,
                    index,
                )),
                Sense::click(),
            )
        })
        .collect::<Vec<_>>();
    let double_clicked = responses.iter().any(|response| response.double_clicked());
    let clicked = responses.iter().any(|response| response.clicked());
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

fn interaction_rects(node: Rect, hide: Rect, inspect: Option<Rect>) -> Vec<Rect> {
    let bottom_limit = inspect.map_or(node.bottom(), |rect| rect.top() - 2.0);
    let mut rects = vec![Rect::from_min_max(
        node.min,
        Pos2::new(hide.left() - 2.0, bottom_limit),
    )];
    if hide.bottom() + 2.0 < bottom_limit {
        rects.push(Rect::from_min_max(
            Pos2::new(hide.left() - 2.0, hide.bottom() + 2.0),
            Pos2::new(node.right(), bottom_limit),
        ));
    }
    if let Some(inspect) = inspect {
        if node.left() < inspect.left() - 2.0 {
            rects.push(Rect::from_min_max(
                Pos2::new(node.left(), inspect.top()),
                Pos2::new(inspect.left() - 2.0, node.bottom()),
            ));
        }
        if inspect.right() + 2.0 < node.right() {
            rects.push(Rect::from_min_max(
                Pos2::new(inspect.right() + 2.0, inspect.top()),
                node.max,
            ));
        }
    }
    rects
        .into_iter()
        .filter(|rect| rect.width() > 1.0 && rect.height() > 1.0)
        .collect()
}

fn inspect_scope(node: &VisualNode) -> Option<AuditScope> {
    let path = node.path.clone()?;
    match node.kind {
        VisualNodeKind::Project => Some(AuditScope::Repository),
        VisualNodeKind::Directory => Some(AuditScope::Folder { path }),
        VisualNodeKind::File => Some(AuditScope::File { path }),
        VisualNodeKind::Container | VisualNodeKind::Symbol | VisualNodeKind::Unresolved => None,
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
