use std::path::Path;

use eframe::egui::{self, Color32, RichText};
use observatory_project_state::{CustomFileCategory, ObserveColors, RgbColor};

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
pub(crate) enum NodeCategoryKey {
    BuiltIn(NodeCategory),
    Custom(usize),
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

pub(crate) fn node_color(
    node: &VisualNode,
    colors: &ObserveColors,
    custom_categories: &[CustomFileCategory],
) -> Color32 {
    match node_category(node, custom_categories) {
        NodeCategoryKey::BuiltIn(category) => category_color(category, colors),
        NodeCategoryKey::Custom(index) => custom_categories
            .get(index)
            .map_or_else(|| category_color(NodeCategory::OtherFile, colors), |category| {
                rgb_color(category.color)
            }),
    }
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
    rgb_color(color)
}

pub(crate) fn rgb_color(color: RgbColor) -> Color32 {
    Color32::from_rgb(color.red, color.green, color.blue)
}

pub(crate) fn node_category(
    node: &VisualNode,
    custom_categories: &[CustomFileCategory],
) -> NodeCategoryKey {
    match node.kind {
        VisualNodeKind::Project => NodeCategoryKey::BuiltIn(NodeCategory::Project),
        VisualNodeKind::Directory => NodeCategoryKey::BuiltIn(
            node.path
                .as_deref()
                .map_or(NodeCategory::Folder, directory_category),
        ),
        VisualNodeKind::File => node.path.as_deref().map_or(
            NodeCategoryKey::BuiltIn(NodeCategory::OtherFile),
            |path| file_category(path, custom_categories),
        ),
        VisualNodeKind::Container => NodeCategoryKey::BuiltIn(NodeCategory::Container),
        VisualNodeKind::Symbol => NodeCategoryKey::BuiltIn(NodeCategory::Symbol),
        VisualNodeKind::Unresolved => NodeCategoryKey::BuiltIn(NodeCategory::Unresolved),
    }
}

pub(crate) fn is_readme_node(node: &VisualNode) -> bool {
    node.kind == VisualNodeKind::File
        && node.path.as_deref().is_some_and(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| is_readme(&name.to_ascii_lowercase()))
        })
}

pub(crate) fn is_rust_node(node: &VisualNode) -> bool {
    node.kind == VisualNodeKind::File
        && node.path.as_deref().is_some_and(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| is_rust_file(&name.to_ascii_lowercase()))
        })
}

pub(crate) fn sort_rank(
    node: &VisualNode,
    custom_categories: &[CustomFileCategory],
) -> usize {
    match node.kind {
        VisualNodeKind::Project => 0,
        VisualNodeKind::Directory => 10,
        VisualNodeKind::File => match node_category(node, custom_categories) {
            NodeCategoryKey::BuiltIn(NodeCategory::Readme) => 20,
            NodeCategoryKey::Custom(index) => 30 + index,
            NodeCategoryKey::BuiltIn(NodeCategory::Git) => 200,
            NodeCategoryKey::BuiltIn(NodeCategory::Rust) => 210,
            NodeCategoryKey::BuiltIn(NodeCategory::OtherFile) => 220,
            NodeCategoryKey::BuiltIn(_) => 230,
        },
        VisualNodeKind::Container => 10,
        VisualNodeKind::Symbol => 20,
        VisualNodeKind::Unresolved => 200,
    }
}

fn directory_category(path: &Path) -> NodeCategory {
    if is_git_path(path) {
        NodeCategory::Git
    } else {
        NodeCategory::Folder
    }
}

pub(crate) fn is_git_path(path: &Path) -> bool {
    path.components().any(|component| {
        component.as_os_str().to_str().is_some_and(|name| {
            name.eq_ignore_ascii_case(".github") || name.eq_ignore_ascii_case(".git")
        })
    }) || path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.to_ascii_lowercase().starts_with(".git"))
}

fn file_category(path: &Path, custom_categories: &[CustomFileCategory]) -> NodeCategoryKey {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if is_readme(&name) {
        NodeCategoryKey::BuiltIn(NodeCategory::Readme)
    } else if let Some(index) = custom_categories
        .iter()
        .position(|category| custom_category_matches(category, &name))
    {
        NodeCategoryKey::Custom(index)
    } else if is_git_path(path) {
        NodeCategoryKey::BuiltIn(NodeCategory::Git)
    } else if is_rust_file(&name) {
        NodeCategoryKey::BuiltIn(NodeCategory::Rust)
    } else {
        NodeCategoryKey::BuiltIn(NodeCategory::OtherFile)
    }
}

fn custom_category_matches(category: &CustomFileCategory, lower_name: &str) -> bool {
    comma_values(&category.file_names).any(|pattern| pattern == lower_name)
        || comma_values(&category.extensions).any(|extension| {
            let suffix = if extension.starts_with('.') {
                extension
            } else {
                format!(".{extension}")
            };
            lower_name.ends_with(&suffix)
        })
}

fn comma_values(value: &str) -> impl Iterator<Item = String> + '_ {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_ascii_lowercase)
}

fn is_readme(name: &str) -> bool {
    matches!(name, "readme" | "readme.md" | "readme.txt" | "readme.rst")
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

    use observatory_project_state::CustomFileCategory;

    use super::{NodeCategory, NodeCategoryKey, file_category};

    #[test]
    fn file_categories_are_distinct_and_predictable() {
        let custom = Vec::new();
        assert_eq!(
            file_category(Path::new("README.md"), &custom),
            NodeCategoryKey::BuiltIn(NodeCategory::Readme)
        );
        assert_eq!(
            file_category(Path::new(".gitignore"), &custom),
            NodeCategoryKey::BuiltIn(NodeCategory::Git)
        );
        assert_eq!(
            file_category(Path::new(".github/workflows/ci.yml"), &custom),
            NodeCategoryKey::BuiltIn(NodeCategory::Git)
        );
        assert_eq!(
            file_category(Path::new(".github/README.md"), &custom),
            NodeCategoryKey::BuiltIn(NodeCategory::Readme)
        );
        assert_eq!(
            file_category(Path::new("Cargo.toml"), &custom),
            NodeCategoryKey::BuiltIn(NodeCategory::Rust)
        );
    }

    #[test]
    fn custom_extensions_and_names_override_general_file_groups() {
        let custom = vec![CustomFileCategory {
            name: "Configuration".to_owned(),
            extensions: ".toml, yaml".to_owned(),
            file_names: ".env, Dockerfile".to_owned(),
            ..CustomFileCategory::default()
        }];
        assert_eq!(
            file_category(Path::new("settings.yaml"), &custom),
            NodeCategoryKey::Custom(0)
        );
        assert_eq!(
            file_category(Path::new("Cargo.toml"), &custom),
            NodeCategoryKey::Custom(0)
        );
        assert_eq!(
            file_category(Path::new(".env"), &custom),
            NodeCategoryKey::Custom(0)
        );
    }
}
