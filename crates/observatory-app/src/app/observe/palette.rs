use std::path::Path;

use eframe::egui::{self, Color32, RichText};
use observatory_project_state::{ObserveColors, RgbColor};

use super::model::{VisualNode, VisualNodeKind};
use crate::theme::MUTED;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PaletteAction {
    None,
    Save,
    Cancel,
}

pub(crate) fn show_editor(
    context: &egui::Context,
    open: &mut bool,
    colors: &mut ObserveColors,
) -> PaletteAction {
    if !*open {
        return PaletteAction::None;
    }
    let mut action = PaletteAction::None;
    egui::Window::new("Observe colors")
        .open(open)
        .resizable(true)
        .default_width(420.0)
        .show(context, |ui| {
            ui.label(
                RichText::new(
                    "These colors are stored only for the currently open project. Confidence remains visible on links and node badges.",
                )
                .color(MUTED),
            );
            ui.add_space(8.0);
            color_row(ui, "Project root", &mut colors.project);
            color_row(ui, "Folders", &mut colors.folder);
            color_row(ui, "README files", &mut colors.readme);
            color_row(ui, "Git files", &mut colors.git);
            color_row(ui, "Rust and Cargo", &mut colors.rust);
            color_row(ui, "Other files", &mut colors.other_file);
            color_row(ui, "Classes and containers", &mut colors.container);
            color_row(ui, "Functions and symbols", &mut colors.symbol);
            color_row(ui, "Unresolved references", &mut colors.unresolved);
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Restore defaults").clicked() {
                    *colors = ObserveColors::default();
                }
                if ui.button("Save colors").clicked() {
                    action = PaletteAction::Save;
                }
                if ui.button("Cancel").clicked() {
                    action = PaletteAction::Cancel;
                }
            });
        });
    action
}

pub(crate) fn node_color(node: &VisualNode, colors: &ObserveColors) -> Color32 {
    let color = match node.kind {
        VisualNodeKind::Project => colors.project,
        VisualNodeKind::Directory => node
            .path
            .as_deref()
            .map_or(colors.folder, |path| directory_color(path, colors)),
        VisualNodeKind::File => node
            .path
            .as_deref()
            .map_or(colors.other_file, |path| file_color(path, colors)),
        VisualNodeKind::Container => colors.container,
        VisualNodeKind::Symbol => colors.symbol,
        VisualNodeKind::Unresolved => colors.unresolved,
    };
    Color32::from_rgb(color.red, color.green, color.blue)
}

fn directory_color(path: &Path, colors: &ObserveColors) -> RgbColor {
    if path.components().any(|component| {
        component
            .as_os_str()
            .to_str()
            .is_some_and(|name| name.eq_ignore_ascii_case(".github") || name.eq_ignore_ascii_case(".git"))
    }) {
        colors.git
    } else {
        colors.folder
    }
}

fn file_color(path: &Path, colors: &ObserveColors) -> RgbColor {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let components = path
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>();

    if matches!(name.as_str(), "readme" | "readme.md" | "readme.txt" | "readme.rst") {
        colors.readme
    } else if name.starts_with(".git") || components.iter().any(|component| component == ".github") {
        colors.git
    } else if is_rust_file(&name) {
        colors.rust
    } else {
        colors.other_file
    }
}

fn is_rust_file(name: &str) -> bool {
    name.ends_with(".rs")
        || matches!(
            name,
            "cargo.toml"
                | "cargo.lock"
                | "rust-toolchain.toml"
                | "rust-toolchain"
                | "rustfmt.toml"
                | ".rustfmt.toml"
                | "clippy.toml"
                | ".clippy.toml"
                | "build.rs"
        )
}

fn color_row(ui: &mut egui::Ui, label: &str, color: &mut RgbColor) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        let mut components = color.components();
        if ui.color_edit_button_srgb(&mut components).changed() {
            color.set_components(components);
        }
        ui.label(
            RichText::new(format!(
                "#{:02X}{:02X}{:02X}",
                color.red, color.green, color.blue
            ))
            .monospace()
            .color(MUTED),
        );
    });
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use observatory_project_state::ObserveColors;

    use super::file_color;

    #[test]
    fn file_categories_are_distinct_and_predictable() {
        let colors = ObserveColors::default();
        assert_eq!(file_color(Path::new("README.md"), &colors), colors.readme);
        assert_eq!(file_color(Path::new(".gitignore"), &colors), colors.git);
        assert_eq!(
            file_color(Path::new(".github/workflows/ci.yml"), &colors),
            colors.git
        );
        assert_eq!(file_color(Path::new("Cargo.toml"), &colors), colors.rust);
        assert_eq!(file_color(Path::new("src/main.rs"), &colors), colors.rust);
        assert_eq!(
            file_color(Path::new("docs/spec.md"), &colors),
            colors.other_file
        );
    }
}
