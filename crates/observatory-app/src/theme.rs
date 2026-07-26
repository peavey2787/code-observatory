use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle, Vec2};

pub const ACCENT: Color32 = Color32::from_rgb(91, 168, 255);
pub const GOOD: Color32 = Color32::from_rgb(92, 201, 151);
pub const WARNING: Color32 = Color32::from_rgb(235, 179, 91);
pub const DANGER: Color32 = Color32::from_rgb(238, 111, 119);
pub const MUTED: Color32 = Color32::from_rgb(145, 155, 173);
pub const PANEL: Color32 = Color32::from_rgb(27, 31, 39);
pub const PANEL_ALT: Color32 = Color32::from_rgb(33, 38, 48);
pub const BACKGROUND: Color32 = Color32::from_rgb(20, 23, 29);

pub fn install(context: &egui::Context) {
    let mut style = (*context.style()).clone();
    style.spacing.item_spacing = Vec2::new(9.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.window_margin = egui::Margin::same(12);
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BACKGROUND;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = Color32::from_rgb(15, 18, 23);
    style.visuals.faint_bg_color = PANEL_ALT;
    style.visuals.code_bg_color = Color32::from_rgb(16, 19, 24);
    style.visuals.selection.bg_fill = Color32::from_rgb(47, 91, 141);
    style.visuals.widgets.noninteractive.bg_fill = PANEL;
    style.visuals.widgets.noninteractive.bg_stroke =
        Stroke::new(1.0_f32, Color32::from_rgb(48, 55, 68));
    style.visuals.widgets.inactive.bg_fill = PANEL_ALT;
    style.visuals.widgets.inactive.weak_bg_fill = PANEL_ALT;
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 49, 62);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(49, 59, 74);
    style.text_styles.insert(TextStyle::Heading, FontId::new(24.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Name("Section".into()), FontId::new(17.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Body, FontId::new(15.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Monospace, FontId::new(14.0, FontFamily::Monospace));
    context.set_style(style);
}
