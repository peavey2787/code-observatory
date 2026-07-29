use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use super::{
    canvas::transform_rect,
    layout::CanvasLayout,
    model::{ObserveSelection, ObserveState},
    palette,
};
use crate::theme::MUTED;

pub(crate) fn paint(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    canvas_rect: Rect,
    state: &mut ObserveState,
    canvas_layout: &CanvasLayout,
) {
    let paint_clip = ui.clip_rect().expand(120.0);
    for (index, band) in canvas_layout.bands.iter().enumerate() {
        let rect = transform_rect(canvas_rect, state, band.rect);
        if !paint_clip.intersects(rect) {
            continue;
        }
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
        paint_background(painter, rect, state.zoom, base, selected, band.terminal);
        paint_header(painter, rect, state.zoom, base, band);

        let close_rect = close_rect(rect, state.zoom, band.collapsible_path.is_some());
        let close_clicked = close_rect.is_some_and(|close_rect| {
            ui.put(close_rect, egui::Button::new("×").small())
                .on_hover_text("Close this branch")
                .clicked()
        });
        if close_clicked {
            if let Some(path) = band.collapsible_path.as_deref() {
                state.collapse_directory(path);
                state.selection = Some(ObserveSelection::Directory(path.to_path_buf()));
                ui.ctx().request_repaint();
            }
            continue;
        }

        let header_bottom = (rect.top() + band.header_height * state.zoom).min(rect.bottom());
        let header_right = close_rect.map_or(rect.right(), |close| close.left() - 3.0);
        let header_rect = Rect::from_min_max(rect.min, Pos2::new(header_right, header_bottom));
        let response = ui
            .interact(
                header_rect,
                ui.make_persistent_id((
                    "observe-depth-header",
                    band.section_id.as_deref(),
                    band.depth,
                )),
                Sense::click_and_drag(),
            )
            .on_hover_text("Drag this branch panel to reposition it")
            .on_hover_cursor(CursorIcon::Grab);
        if response.dragged() {
            if let Some(section_id) = band.section_id.as_ref() {
                let delta = ui.input(|input| input.pointer.delta()) / state.zoom.max(0.01);
                *state
                    .branch_offsets
                    .entry(section_id.clone())
                    .or_insert(Vec2::ZERO) += delta;
                state.fit_requested = false;
                state.pending_center_branch = None;
                ui.ctx().request_repaint();
            }
        } else if response.clicked() {
            state.selection = Some(ObserveSelection::Depth {
                depth: band.depth,
                folder_path: band.folder_path.clone(),
                default_name: band.default_name.clone(),
            });
        }
    }
}

fn paint_background(
    painter: &egui::Painter,
    rect: Rect,
    zoom: f32,
    base: Color32,
    selected: bool,
    terminal: bool,
) {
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
    if terminal {
        painter.rect_stroke(
            rect.expand(4.0 * zoom),
            11.0,
            Stroke::new(2.2_f32, base.gamma_multiply(0.48)),
            StrokeKind::Inside,
        );
        painter.rect_stroke(
            rect.expand(8.0 * zoom),
            13.0,
            Stroke::new(1.0_f32, base.gamma_multiply(0.24)),
            StrokeKind::Inside,
        );
    }
}

fn paint_header(
    painter: &egui::Painter,
    rect: Rect,
    zoom: f32,
    base: Color32,
    band: &super::layout::DepthBand,
) {
    let header_painter = painter.with_clip_rect(rect.shrink(5.0 * zoom));
    let mut top = rect.top() + 8.0 * zoom;
    for line in &band.label_lines {
        header_painter.text(
            Pos2::new(rect.left() + 12.0 * zoom, top),
            Align2::LEFT_TOP,
            line,
            FontId::proportional(11.5 * zoom.clamp(0.8, 1.2)),
            base,
        );
        top += 15.0 * zoom;
    }
    for line in &band.description_lines {
        header_painter.text(
            Pos2::new(rect.left() + 12.0 * zoom, top),
            Align2::LEFT_TOP,
            line,
            FontId::proportional(10.5 * zoom.clamp(0.8, 1.2)),
            MUTED,
        );
        top += 14.0 * zoom;
    }
    if band.terminal {
        header_painter.text(
            rect.right_top() + Vec2::new(-12.0 * zoom, 34.0 * zoom),
            Align2::RIGHT_TOP,
            "LEAF DEPTH",
            FontId::proportional(9.5 * zoom.clamp(0.8, 1.2)),
            base,
        );
    }
}

fn close_rect(rect: Rect, zoom: f32, shown: bool) -> Option<Rect> {
    shown.then(|| {
        let size = (22.0 * zoom).clamp(18.0, 28.0);
        Rect::from_min_size(
            Pos2::new(
                rect.right() - size - 7.0 * zoom,
                rect.top() + 7.0 * zoom,
            ),
            Vec2::splat(size),
        )
    })
}
