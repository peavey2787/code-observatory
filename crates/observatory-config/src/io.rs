use std::{fs, path::{Path, PathBuf}};

use anyhow::{Context, Result};
use observatory_project_state::{ProjectStatePaths, ensure_project_state};

use crate::{AdvancedConfig, BasicConfig, ObservatoryConfig};

const BASIC_TEMPLATE: &str = include_str!("../../../observatory.toml");
const ADVANCED_TEMPLATE: &str = include_str!("../../../observatory.advanced.toml");

pub fn ensure_project_config(root: &Path) -> Result<ProjectStatePaths> {
    let paths = ensure_project_state(root)?;
    if !paths.basic_config.exists() {
        fs::write(&paths.basic_config, BASIC_TEMPLATE)
            .with_context(|| format!("write {}", paths.basic_config.display()))?;
    }
    if !paths.advanced_config.exists() {
        fs::write(&paths.advanced_config, ADVANCED_TEMPLATE)
            .with_context(|| format!("write {}", paths.advanced_config.display()))?;
    }
    if !paths.agent_policy.exists() {
        let policy = format!(
            "# Agent policy\n\nProject: `{}`\n\nRead `{}` before any write. Use the project write lease at `{}` and an optimistic content-hash check. Never keep source files open between operations. Abort when the mode is `locked` or `observe_only`.\n",
            paths.project_root.display(),
            paths.access_state.display(),
            paths.write_lock.display(),
        );
        fs::write(&paths.agent_policy, policy)?;
    }
    Ok(paths)
}

pub fn load_config(root: &Path) -> Result<ObservatoryConfig> {
    let paths = ensure_project_config(root)?;
    let basic_text = fs::read_to_string(&paths.basic_config)?;
    let advanced_text = fs::read_to_string(&paths.advanced_config)?;
    let basic = toml::from_str::<BasicConfig>(&basic_text).context("parse basic observatory config")?;
    let advanced =
        toml::from_str::<AdvancedConfig>(&advanced_text).context("parse advanced observatory config")?;
    Ok(ObservatoryConfig { basic, advanced })
}

pub fn basic_config_path(root: &Path) -> Result<PathBuf> {
    Ok(ensure_project_config(root)?.basic_config)
}

pub fn advanced_config_path(root: &Path) -> Result<PathBuf> {
    Ok(ensure_project_config(root)?.advanced_config)
}

pub fn serialize_basic_config(config: &BasicConfig) -> Result<Vec<u8>> {
    let text = toml::to_string_pretty(config).context("serialize basic observatory config")?;
    Ok(text.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_config_outside_the_project() {
        let temp = tempfile::tempdir().expect("temp directory");
        let paths = ensure_project_config(temp.path()).expect("create config");
        let config = load_config(temp.path()).expect("load config");
        assert_eq!(config.basic.max_file_lines, 500);
        assert!(config.basic.automatic_review);
        assert!(paths.advanced_config.exists());
        assert!(!temp.path().join(".observatory").exists());
    }
}
