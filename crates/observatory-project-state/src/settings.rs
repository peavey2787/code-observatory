use std::{fs, io::Write, path::Path};

use anyhow::{Context, Result};
use observatory_domain::{Confidence, SymbolId};
use serde::{Deserialize, Serialize};

use crate::ensure_project_state;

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ObservePreferences {
    pub view: ObserveViewKind,
    pub depth: usize,
    pub show_low_confidence: bool,
}

impl Default for ObservePreferences {
    fn default() -> Self {
        Self {
            view: ObserveViewKind::Topology,
            depth: 3,
            show_low_confidence: true,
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
    let mut file = fs::OpenOptions::new().create_new(true).write(true).open(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(settings)?)?;
    file.flush()?;
    file.sync_all()?;
    fs::rename(&temporary, &paths.settings)
        .with_context(|| format!("replace {}", paths.settings.display()))
}
