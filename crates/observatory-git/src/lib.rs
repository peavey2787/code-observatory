mod command;
mod history;
mod status;

use std::path::Path;

use anyhow::Result;
use observatory_config::ObservatoryConfig;
use observatory_domain::{GitSummary, TemporalCoupling};

pub fn analyze_repository(root: &Path, config: &ObservatoryConfig) -> Result<(GitSummary, Vec<TemporalCoupling>)> {
    if !root.join(".git").exists() && command::git(root, &["rev-parse", "--git-dir"]).is_err() {
        return Ok((GitSummary::default(), Vec::new()));
    }
    let summary = status::read_summary(root, config.basic.recent_commit_limit)?;
    let coupling = history::temporal_coupling(
        root,
        config.basic.recent_commit_limit,
        config.advanced.temporal_coupling_min_commits,
        config.advanced.temporal_coupling_threshold,
    )
    .unwrap_or_default();
    Ok((summary, coupling))
}
