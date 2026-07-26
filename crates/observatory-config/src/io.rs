use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::{AdvancedConfig, BasicConfig, ObservatoryConfig};

const BASIC_TEMPLATE: &str = include_str!("../../../observatory.toml");
const ADVANCED_TEMPLATE: &str = include_str!("../../../observatory.advanced.toml");

pub fn ensure_project_config(root: &Path) -> Result<()> {
    let state_dir = root.join(".observatory");
    fs::create_dir_all(state_dir.join("control"))
        .with_context(|| format!("create {}", state_dir.display()))?;
    fs::create_dir_all(state_dir.join("locks"))?;
    fs::create_dir_all(state_dir.join("backups"))?;

    let basic_path = state_dir.join("config.toml");
    if !basic_path.exists() {
        fs::write(&basic_path, BASIC_TEMPLATE)
            .with_context(|| format!("write {}", basic_path.display()))?;
    }

    let advanced_path = state_dir.join("advanced.toml");
    if !advanced_path.exists() {
        fs::write(&advanced_path, ADVANCED_TEMPLATE)
            .with_context(|| format!("write {}", advanced_path.display()))?;
    }

    let policy_path = state_dir.join("AGENT_POLICY.md");
    if !policy_path.exists() {
        fs::write(
            policy_path,
            "# Agent policy\n\nRead `.observatory/control/agent-access.json` before any write. Use the project write lease and optimistic hash check. Never keep source files open between operations. Abort when the mode is `locked` or `observe_only`.\n",
        )?;
    }
    Ok(())
}

pub fn load_config(root: &Path) -> Result<ObservatoryConfig> {
    ensure_project_config(root)?;
    let state_dir = root.join(".observatory");
    let basic_text = fs::read_to_string(state_dir.join("config.toml"))?;
    let advanced_text = fs::read_to_string(state_dir.join("advanced.toml"))?;
    let basic = toml::from_str::<BasicConfig>(&basic_text).context("parse basic observatory config")?;
    let advanced =
        toml::from_str::<AdvancedConfig>(&advanced_text).context("parse advanced observatory config")?;
    Ok(ObservatoryConfig { basic, advanced })
}

pub fn serialize_basic_config(config: &BasicConfig) -> Result<Vec<u8>> {
    let text = toml::to_string_pretty(config).context("serialize basic observatory config")?;
    Ok(text.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_loads_project_config() {
        let temp = tempfile::tempdir().expect("temp directory");
        ensure_project_config(temp.path()).expect("create config");
        let config = load_config(temp.path()).expect("load config");
        assert_eq!(config.basic.max_file_lines, 500);
        assert!(temp.path().join(".observatory/advanced.toml").exists());
    }
}
