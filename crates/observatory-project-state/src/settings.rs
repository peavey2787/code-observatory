use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use observatory_domain::{Confidence, SymbolId};
use serde::{Deserialize, Serialize};

use crate::{AuditPreferences, ensure_project_state};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ObserveViewKind {
    #[default]
    Topology,
    Symbols,
    Dependencies,
}

impl ObserveViewKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Topology => "Files and folders",
            Self::Symbols => "Symbols",
            Self::Dependencies => "Dependencies",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ObserveQuickFilter {
    #[default]
    All,
    FoldersOnly,
    ReadmesOnly,
    RustCargoOnly,
}

impl ObserveQuickFilter {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All nodes",
            Self::FoldersOnly => "Only folders",
            Self::ReadmesOnly => "Only README files",
            Self::RustCargoOnly => "Only Rust and Cargo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl RgbColor {
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    #[must_use]
    pub const fn components(self) -> [u8; 3] {
        [self.red, self.green, self.blue]
    }

    pub fn set_components(&mut self, components: [u8; 3]) {
        self.red = components[0];
        self.green = components[1];
        self.blue = components[2];
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObserveColors {
    pub project: RgbColor,
    pub folder: RgbColor,
    pub readme: RgbColor,
    pub git: RgbColor,
    pub rust: RgbColor,
    pub other_file: RgbColor,
    pub container: RgbColor,
    pub symbol: RgbColor,
    pub unresolved: RgbColor,
}

impl Default for ObserveColors {
    fn default() -> Self {
        Self {
            project: RgbColor::new(91, 168, 255),
            folder: RgbColor::new(220, 174, 92),
            readme: RgbColor::new(92, 201, 151),
            git: RgbColor::new(238, 111, 119),
            rust: RgbColor::new(222, 123, 74),
            other_file: RgbColor::new(145, 155, 173),
            container: RgbColor::new(177, 140, 255),
            symbol: RgbColor::new(92, 201, 151),
            unresolved: RgbColor::new(235, 179, 91),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObserveVisibility {
    pub project: bool,
    pub folders: bool,
    pub readme: bool,
    pub git: bool,
    pub rust: bool,
    pub other_files: bool,
    pub containers: bool,
    pub symbols: bool,
    pub unresolved: bool,
}

impl Default for ObserveVisibility {
    fn default() -> Self {
        Self {
            project: true,
            folders: true,
            readme: true,
            git: true,
            rust: true,
            other_files: true,
            containers: true,
            symbols: true,
            unresolved: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HiddenObserveNode {
    pub id: String,
    pub label: String,
    pub path: Option<PathBuf>,
    pub hide_descendants: bool,
}

impl Default for HiddenObserveNode {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            path: None,
            hide_descendants: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomFileCategory {
    pub name: String,
    pub extensions: String,
    pub file_names: String,
    pub color: RgbColor,
    pub visible: bool,
}

impl Default for CustomFileCategory {
    fn default() -> Self {
        Self {
            name: "Custom files".to_owned(),
            extensions: String::new(),
            file_names: String::new(),
            color: RgbColor::new(84, 190, 210),
            visible: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DepthAppearance {
    pub depth: usize,
    pub folder_path: Option<PathBuf>,
    pub name: String,
    pub description: String,
    pub color: RgbColor,
}

impl Default for DepthAppearance {
    fn default() -> Self {
        Self {
            depth: 1,
            folder_path: None,
            name: String::new(),
            description: String::new(),
            color: RgbColor::new(91, 168, 255),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ObservePreferences {
    pub view: ObserveViewKind,
    pub quick_filter: ObserveQuickFilter,
    pub layers_shown: usize,
    pub show_low_confidence: bool,
    pub show_connections: bool,
    pub progressive_tree: bool,
    pub show_actions_panel: bool,
    pub visibility: ObserveVisibility,
    pub colors: ObserveColors,
    pub custom_file_categories: Vec<CustomFileCategory>,
    pub hidden_nodes: Vec<HiddenObserveNode>,
    pub depth_appearances: Vec<DepthAppearance>,
}

impl Default for ObservePreferences {
    fn default() -> Self {
        Self {
            view: ObserveViewKind::Topology,
            quick_filter: ObserveQuickFilter::All,
            layers_shown: 1,
            show_low_confidence: true,
            show_connections: true,
            progressive_tree: false,
            show_actions_panel: true,
            visibility: ObserveVisibility::default(),
            colors: ObserveColors::default(),
            custom_file_categories: Vec::new(),
            hidden_nodes: Vec::new(),
            depth_appearances: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceCorrection {
    pub edge_id: String,
    pub target_symbol_id: Option<SymbolId>,
    pub confidence: Confidence,
    pub suppressed: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ProjectSettings {
    pub observe: ObservePreferences,
    pub audit: AuditPreferences,
    pub reference_corrections: Vec<ReferenceCorrection>,
}

pub fn load_project_settings(root: &Path) -> Result<ProjectSettings> {
    let paths = ensure_project_state(root)?;
    if !paths.settings.exists() {
        let settings = ProjectSettings::default();
        save_project_settings(root, &settings)?;
        return Ok(settings);
    }
    serde_json::from_slice(&fs::read(&paths.settings)?)
        .with_context(|| format!("parse {}", paths.settings.display()))
}

pub fn save_project_settings(root: &Path, settings: &ProjectSettings) -> Result<()> {
    let paths = ensure_project_state(root)?;
    let parent = paths.settings.parent().context("project settings have no parent")?;
    fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".project-settings-{}.tmp", uuid::Uuid::new_v4()));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(settings)?)?;
    file.flush()?;
    file.sync_all()?;
    fs::rename(&temporary, &paths.settings)
        .with_context(|| format!("replace {}", paths.settings.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_project_settings_receive_observe_defaults() {
        let settings: ProjectSettings = serde_json::from_str(
            concat!(
                r#"{"observe":{"view":"topology","show_low_confidence":true},"#,
                r#""reference_corrections":[]}"#
            ),
        )
        .expect("deserialize settings");
        assert_eq!(settings.observe.quick_filter, ObserveQuickFilter::All);
        assert_eq!(settings.observe.layers_shown, 1);
        assert_eq!(settings.observe.colors, ObserveColors::default());
        assert!(settings.observe.show_connections);
        assert!(!settings.observe.progressive_tree);
        assert!(settings.observe.show_actions_panel);
        assert_eq!(settings.observe.visibility, ObserveVisibility::default());
        assert!(settings.observe.custom_file_categories.is_empty());
        assert!(settings.observe.hidden_nodes.is_empty());
        assert!(settings.observe.depth_appearances.is_empty());
    }
}
