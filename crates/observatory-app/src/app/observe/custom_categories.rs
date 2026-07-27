use eframe::egui::{self, RichText};
use observatory_project_state::{CustomFileCategory, RgbColor};

use crate::theme::MUTED;

#[derive(Debug, Clone, Copy)]
enum ListAction {
    MoveUp(usize),
    MoveDown(usize),
    Remove(usize),
}

pub(crate) fn show(ui: &mut egui::Ui, categories: &mut Vec<CustomFileCategory>) -> bool {
    let mut changed = false;
    let mut list_action = None;

    ui.label(RichText::new("Custom file groups").strong());
    ui.add(
        egui::Label::new(
            RichText::new(
                concat!(
                    "Match comma-separated extensions or exact file names, then assign a ",
                    "project-specific color and visibility."
                ),
            )
            .small()
            .color(MUTED),
        )
        .wrap(),
    );
    ui.add_space(4.0);

    let category_count = categories.len();
    for (index, category) in categories.iter_mut().enumerate() {
        let display_name = if category.name.trim().is_empty() {
            format!("Custom group {}", index + 1)
        } else {
            category.name.clone()
        };

        ui.push_id(("custom-file-category", index), |ui| {
            egui::CollapsingHeader::new(display_name)
                .default_open(false)
                .show(ui, |ui| {
                    changed |= ui
                        .checkbox(&mut category.visible, "Show this group")
                        .changed();

                    ui.label("Group name");
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut category.name)
                                .hint_text("Configuration files")
                                .desired_width(ui.available_width().max(1.0)),
                        )
                        .changed();

                    ui.label("Extensions");
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut category.extensions)
                                .hint_text(".proto, .graphql, toml")
                                .desired_width(ui.available_width().max(1.0)),
                        )
                        .changed();

                    ui.label("Exact file names");
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut category.file_names)
                                .hint_text(".env, Dockerfile, LICENSE")
                                .desired_width(ui.available_width().max(1.0)),
                        )
                        .changed();

                    ui.horizontal_wrapped(|ui| {
                        ui.label("Color");
                        let mut components = category.color.components();
                        if ui.color_edit_button_srgb(&mut components).changed() {
                            category.color.set_components(components);
                            changed = true;
                        }
                        ui.label(
                            RichText::new(format!(
                                "#{:02X}{:02X}{:02X}",
                                category.color.red, category.color.green, category.color.blue
                            ))
                            .monospace()
                            .color(MUTED),
                        );
                    });

                    ui.horizontal_wrapped(|ui| {
                        if index > 0 && ui.small_button("Move up").clicked() {
                            list_action = Some(ListAction::MoveUp(index));
                        }
                        if index + 1 < category_count && ui.small_button("Move down").clicked() {
                            list_action = Some(ListAction::MoveDown(index));
                        }
                        if ui.small_button("Remove group").clicked() {
                            list_action = Some(ListAction::Remove(index));
                        }
                    });
                });
        });
    }

    if let Some(action) = list_action {
        match action {
            ListAction::MoveUp(index) => categories.swap(index, index - 1),
            ListAction::MoveDown(index) => categories.swap(index, index + 1),
            ListAction::Remove(index) => {
                categories.remove(index);
            }
        }
        changed = true;
    }

    if ui.button("Add custom file group").clicked() {
        let category = CustomFileCategory {
            color: next_color(categories.len()),
            ..CustomFileCategory::default()
        };
        categories.push(category);
        changed = true;
    }

    changed
}

fn next_color(index: usize) -> RgbColor {
    const COLORS: [RgbColor; 6] = [
        RgbColor::new(84, 190, 210),
        RgbColor::new(196, 138, 240),
        RgbColor::new(105, 196, 126),
        RgbColor::new(232, 154, 78),
        RgbColor::new(221, 105, 142),
        RgbColor::new(117, 154, 238),
    ];
    COLORS[index % COLORS.len()]
}
