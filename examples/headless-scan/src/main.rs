use std::{env, path::PathBuf};

use anyhow::{Context, Result};
use observatory_analysis::{calculate_impact, scan_project};
use observatory_config::load_config;
use observatory_git::analyze_repository;
use observatory_guard::{evaluate_structure_baselines, initialize_access};

fn main() -> Result<()> {
    let root = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or(env::current_dir().context("read current directory")?);
    let config = load_config(&root)?;
    let mut snapshot = scan_project(&root, &config)?;
    let (git, coupling) = analyze_repository(&root, &config)?;
    snapshot.git = git;
    snapshot.temporal_coupling = coupling;
    snapshot.alerts.extend(evaluate_structure_baselines(&snapshot, &config)?);
    snapshot.agent_access = initialize_access(&root, config.basic.agent_access.default_mode)?.mode;
    snapshot.affected = calculate_impact(&snapshot, &config);
    println!("{}", serde_json::to_string_pretty(&snapshot)?);
    Ok(())
}
