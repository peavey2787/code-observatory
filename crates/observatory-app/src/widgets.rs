use eframe::egui::{self, Color32, RichText, Ui};
use observatory_domain::{Confidence, Severity};

use crate::theme::{ACCENT, DANGER, GOOD, MUTED, PANEL_ALT, WARNING};

pub fn page_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.heading(title);
    ui.add_space(2.0);
    ui.label(RichText::new(subtitle).color(MUTED));
    ui.add_space(12.0);
}

pub fn section_title(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).text_style(egui::TextStyle::Name("Section".into())).strong());
    ui.add_space(4.0);
}

pub fn metric_card(ui: &mut Ui, label: &str, value: impl ToString, detail: &str) {
    egui::Frame::new()
        .fill(PANEL_ALT)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_min_width(155.0);
            ui.label(RichText::new(label).color(MUTED));
            ui.label(RichText::new(value.to_string()).size(25.0).strong());
            ui.label(RichText::new(detail).small().color(MUTED));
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
            ui.label(RichText::new(text).small().strong().color(color));
        });
}

pub fn empty_state(ui: &mut Ui, title: &str, detail: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(48.0);
        ui.label(RichText::new(title).size(20.0).strong());
        ui.add_space(6.0);
        ui.label(RichText::new(detail).color(MUTED));
    });
}

pub fn horizontal_rule(ui: &mut Ui) {
    ui.add_space(5.0);
    ui.separator();
    ui.add_space(5.0);
}
