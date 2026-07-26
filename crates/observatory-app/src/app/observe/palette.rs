use std::path::Path;

use eframe::egui::{self, Color32, RichText};
use observatory_project_state::{ObserveColors, RgbColor};

use super::model::{VisualNode, VisualNodeKind};
use crate::theme::MUTED;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeCategory {
    Project,
    Folder,
    Readme,
    Git,
    Rust,
    OtherFile,
    Container,
    Symbol,
    Unresolved,
}

impl NodeCategory {
    pub(crate) const ALL: [Self; 9] = [
        Self::Project,
        Self::Folder,
        Self::Readme,
        Self::Git,
        Self::Rust,
        Self::OtherFile,
        Self::Container,
        Self::Symbol,
        Self::Unresolved,
    ];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Project => "Project root",
            Self::Folder => "Folders",
            Self::Readme => "README files",
            Self::Git => "Git files",
            Self::Rust => "Rust and Cargo",
            Self::OtherFile => "Other files",
            Self::Container => "Classes and containers",
            Self::Symbol => "Functions and symbols",
            Self::Unresolved => "Unresolved references",
        }
    }
}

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
                    concat!(
                        "These colors are stored only for the currently open project. ",
                        "Confidence remains visible on links and node badges."
                    ),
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
    category_color(node_category(node), colors)
}

pub(crate) fn category_color(category: NodeCategory, colors: &ObserveColors) -> Color32 {
    let color = match category {
        NodeCategory::Project => colors.project,
        NodeCategory::Folder => colors.folder,
        NodeCategory::Readme => colors.readme,
        NodeCategory::Git => colors.git,
        NodeCategory::Rust => colors.rust,
        NodeCategory::OtherFile => colors.other_file,
        NodeCategory::Container => colors.container,
        NodeCategory::Symbol => colors.symbol,
        NodeCategory::Unresolved => colors.unresolved,
    };
    Color32::from_rgb(color.red, color.green, color.blue)
}

pub(crate) fn node_category(node: &VisualNode) -> NodeCategory {
    match node.kind {
        VisualNodeKind::Project => NodeCategory::Project,
        VisualNodeKind::Directory => node
            .path
            .as_deref()
            .map_or(NodeCategory::Folder, directory_category),
        VisualNodeKind::File => node
            .path
            .as_deref()
            .map_or(NodeCategory::OtherFile, file_category),
        VisualNodeKind::Container => NodeCategory::Container,
        VisualNodeKind::Symbol => NodeCategory::Symbol,
        VisualNodeKind::Unresolved => NodeCategory::Unresolved,
    }
}

fn directory_category(path: &Path) -> NodeCategory {
    if path.components().any(|component| {
        component.as_os_str().to_str().is_some_and(|name| {
            name.eq_ignore_ascii_case(".github") || name.eq_ignore_ascii_case(".git")
        })
    }) {
        NodeCategory::Git
    } else {
        NodeCategory::Folder
    }
}

fn file_category(path: &Path) -> NodeCategory {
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

    if name.starts_with(".git") || components.iter().any(|component| component == ".github")
    {
        NodeCategory::Git
    } else if matches!(
        name.as_str(),
        "readme" | "readme.md" | "readme.txt" | "readme.rst"
    ) {
        NodeCategory::Readme
    } else if is_rust_file(&name) {
        NodeCategory::Rust
    } else {
        NodeCategory::OtherFile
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

    use super::{NodeCategory, file_category};

    #[test]
    fn file_categories_are_distinct_and_predictable() {
        assert_eq!(file_category(Path::new("README.md")), NodeCategory::Readme);
        assert_eq!(file_category(Path::new(".gitignore")), NodeCategory::Git);
        assert_eq!(
            file_category(Path::new(".github/workflows/ci.yml")),
            NodeCategory::Git
        );
        assert_eq!(
            file_category(Path::new(".github/README.md")),
            NodeCategory::Git
        );
        assert_eq!(file_category(Path::new("Cargo.toml")), NodeCategory::Rust);
        assert_eq!(file_category(Path::new("src/main.rs")), NodeCategory::Rust);
        assert_eq!(
            file_category(Path::new("docs/spec.md")),
            NodeCategory::OtherFile
        );
    }
}
