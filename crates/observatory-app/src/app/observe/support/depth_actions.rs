use std::path::Path;

use eframe::egui::{self, RichText};
use observatory_domain::Confidence;
use observatory_project_state::{DepthAppearance, RgbColor};

use crate::{
    app::ObservatoryApp,
    theme::MUTED,
    widgets,
};

impl ObservatoryApp {
    pub(super) fn depth_actions(
        &mut self,
        ui: &mut egui::Ui,
        depth: usize,
        folder_path: Option<&Path>,
        default_name: &str,
    ) {
        self.selection_heading(
            ui,
            format!("Depth {depth} · {default_name}"),
            "Folder-scoped depth background",
            Confidence::Exact,
        );
        ui.add(
            egui::Label::new(
                RichText::new(
                    concat!(
                        "The name, description, and color follow this folder when it moves ",
                        "between displayed depths or becomes the focused root."
                    ),
                )
                .small()
                .color(MUTED),
            )
            .wrap(),
        );
        if let Some(path) = folder_path {
            let scope = if path.as_os_str().is_empty() {
                "Project root".to_owned()
            } else {
                path.display().to_string()
            };
            ui.label(RichText::new(format!("Folder: {scope}")).small().monospace());
        }
        ui.add_space(8.0);

        let exact_existing = self
            .observe
            .settings
            .observe
            .depth_appearances
            .iter()
            .find(|appearance| depth_scope_matches(appearance, folder_path, depth))
            .cloned();
        let legacy_existing = folder_path
            .is_some()
            .then(|| {
                self.observe
                    .settings
                    .observe
                    .depth_appearances
                    .iter()
                    .find(|appearance| {
                        appearance.folder_path.is_none() && appearance.depth == depth
                    })
                    .cloned()
            })
            .flatten();
        let had_existing = exact_existing.is_some();
        let mut appearance = exact_existing
            .or(legacy_existing)
            .unwrap_or_else(|| DepthAppearance {
                depth,
                folder_path: folder_path.map(Path::to_path_buf),
                name: default_name.to_owned(),
                color: default_depth_color(depth),
                ..DepthAppearance::default()
            });
        appearance.depth = depth;
        appearance.folder_path = folder_path.map(Path::to_path_buf);
        if appearance.name.trim().is_empty() {
            appearance.name = default_name.to_owned();
        }

        let mut changed = false;
        ui.label("Name");
        changed |= ui
            .add(
                egui::TextEdit::singleline(&mut appearance.name)
                    .hint_text(default_name)
                    .desired_width(ui.available_width().max(1.0)),
            )
            .changed();
        ui.label("Description");
        changed |= ui
            .add(
                egui::TextEdit::multiline(&mut appearance.description)
                    .hint_text("What this folder represents in this project")
                    .desired_rows(3)
                    .desired_width(ui.available_width().max(1.0)),
            )
            .changed();
        ui.horizontal_wrapped(|ui| {
            ui.label("Background color");
            let mut components = appearance.color.components();
            if ui.color_edit_button_srgb(&mut components).changed() {
                appearance.color.set_components(components);
                changed = true;
            }
        });

        if changed {
            upsert_depth_appearance(
                &mut self.observe.settings.observe.depth_appearances,
                appearance,
            );
            self.observe.settings_dirty = true;
        }
        if had_existing && widgets::full_width_button(ui, "Reset depth appearance").clicked() {
            self.observe
                .settings
                .observe
                .depth_appearances
                .retain(|appearance| !depth_scope_matches(appearance, folder_path, depth));
            self.observe.settings_dirty = true;
        }
    }
}

fn depth_scope_matches(
    appearance: &DepthAppearance,
    folder_path: Option<&Path>,
    depth: usize,
) -> bool {
    match folder_path {
        Some(path) => appearance.folder_path.as_deref() == Some(path),
        None => appearance.folder_path.is_none() && appearance.depth == depth,
    }
}

fn upsert_depth_appearance(
    appearances: &mut Vec<DepthAppearance>,
    replacement: DepthAppearance,
) {
    if let Some(existing) = appearances.iter_mut().find(|appearance| {
        if replacement.folder_path.is_some() {
            appearance.folder_path == replacement.folder_path
        } else {
            appearance.folder_path.is_none() && appearance.depth == replacement.depth
        }
    }) {
        *existing = replacement;
    } else {
        appearances.push(replacement);
        appearances.sort_by(|left, right| {
            left.folder_path
                .cmp(&right.folder_path)
                .then_with(|| left.depth.cmp(&right.depth))
        });
    }
}

fn default_depth_color(depth: usize) -> RgbColor {
    if depth % 2 == 0 {
        RgbColor::new(91, 168, 255)
    } else {
        RgbColor::new(145, 155, 173)
    }
}
