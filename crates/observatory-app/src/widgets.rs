use eframe::egui::{self, Color32, RichText, Ui};
use observatory_domain::{Confidence, Severity};

use crate::theme::{ACCENT, DANGER, GOOD, MUTED, PANEL_ALT, WARNING};

pub fn scroll_page<R>(
    ui: &mut Ui,
    id: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(1.0));
            add_contents(ui)
        })
        .inner
}

pub fn responsive_grid<T>(
    ui: &mut Ui,
    minimum_cell_width: f32,
    maximum_columns: usize,
    items: &[T],
    mut render: impl FnMut(&mut Ui, &T),
) {
    if items.is_empty() {
        return;
    }
    let spacing = ui.spacing().item_spacing.x;
    let columns = responsive_column_count(
        ui.available_width(),
        spacing,
        minimum_cell_width,
        maximum_columns,
        items.len(),
    );

    for row in items.chunks(columns) {
        ui.columns(columns, |column_uis| {
            for (index, column) in column_uis.iter_mut().enumerate() {
                if let Some(item) = row.get(index) {
                    column.set_width(column.available_width());
                    render(column, item);
                }
            }
        });
        ui.add_space(spacing);
    }
}

fn responsive_column_count(
    available_width: f32,
    spacing: f32,
    minimum_cell_width: f32,
    maximum_columns: usize,
    item_count: usize,
) -> usize {
    let available = available_width.max(1.0);
    let minimum = minimum_cell_width.max(1.0);
    let fitting = ((available + spacing) / (minimum + spacing)).floor() as usize;
    fitting
        .clamp(1, maximum_columns.max(1))
        .min(item_count.max(1))
}

pub fn full_width_button(ui: &mut Ui, label: &str) -> egui::Response {
    let width = ui.available_width().max(1.0);
    ui.add_sized([width, 30.0], egui::Button::new(label))
}

pub fn page_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.heading(title);
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(subtitle).color(MUTED)).wrap());
    ui.add_space(12.0);
}

pub fn section_title(ui: &mut Ui, title: &str) {
    ui.label(
        RichText::new(title)
            .text_style(egui::TextStyle::Name("Section".into()))
            .strong(),
    );
    ui.add_space(4.0);
}

pub fn metric_card(ui: &mut Ui, label: &str, value: impl ToString, detail: &str) {
    egui::Frame::new()
        .fill(PANEL_ALT)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(92.0);
            ui.label(RichText::new(label).color(MUTED));
            ui.label(RichText::new(value.to_string()).size(25.0).strong());
            ui.add(egui::Label::new(RichText::new(detail).color(MUTED)).wrap());
        });
}

pub fn severity_badge(ui: &mut Ui, severity: Severity) {
    let color = match severity {
        Severity::Info => ACCENT,
        Severity::Warning => WARNING,
        Severity::Error | Severity::Critical => DANGER,
    };
    badge(ui, severity.label(), color);
}

pub fn confidence_badge(ui: &mut Ui, confidence: Confidence) {
    let color = match confidence {
        Confidence::Low => MUTED,
        Confidence::Medium => WARNING,
        Confidence::High => GOOD,
        Confidence::Exact => ACCENT,
    };
    badge(ui, confidence.label(), color);
}

pub fn badge(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.16))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(text).small().strong().color(color)).wrap(),
            );
        });
}

pub fn empty_state(ui: &mut Ui, title: &str, detail: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(48.0);
        ui.label(RichText::new(title).size(20.0).strong());
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(detail).color(MUTED)).wrap());
    });
}

#[cfg(test)]
mod tests {
    use super::responsive_column_count;

    #[test]
    fn responsive_columns_stack_before_content_can_overflow() {
        assert_eq!(responsive_column_count(170.0, 8.0, 180.0, 4, 8), 1);
        assert_eq!(responsive_column_count(520.0, 8.0, 180.0, 4, 8), 2);
        assert_eq!(responsive_column_count(760.0, 8.0, 180.0, 4, 8), 4);
        assert_eq!(responsive_column_count(2_000.0, 8.0, 180.0, 4, 2), 2);
    }
}
