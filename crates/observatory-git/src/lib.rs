mod command;
mod history;
mod status;

use std::path::{Path, PathBuf};

use anyhow::Result;
use observatory_config::ObservatoryConfig;
use observatory_domain::{GitSummary, TemporalCoupling};

pub fn analyze_repository(
    root: &Path,
    config: &ObservatoryConfig,
) -> Result<(GitSummary, Vec<TemporalCoupling>)> {
    if !is_selected_worktree_root(root) {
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

/// Git searches parent directories by default. Code Observatory must not attach
/// a selected project to an unrelated ancestor repository, because doing so can
/// display that ancestor's branch, history, and working-tree state. A project
/// owns Git data only when the selected canonical directory is the worktree root.
fn is_selected_worktree_root(root: &Path) -> bool {
    let Ok(selected_root) = root.canonicalize() else {
        return false;
    };
    let Ok(output) = command::git(root, &["rev-parse", "--show-toplevel"]) else {
        return false;
    };
    let worktree = PathBuf::from(output.trim());
    worktree
        .canonicalize()
        .is_ok_and(|worktree_root| worktree_root == selected_root)
}

#[cfg(test)]
mod tests {
    use std::{fs, process::Command};

    use super::is_selected_worktree_root;

    fn git_init(path: &std::path::Path) {
        let status = Command::new("git")
            .arg("init")
            .arg("--quiet")
            .arg(path)
            .status()
            .expect("run git init");
        assert!(status.success());
    }

    #[test]
    fn selected_repository_root_owns_git_state() {
        let project = tempfile::tempdir().expect("project");
        git_init(project.path());
        assert!(is_selected_worktree_root(project.path()));
    }

    #[test]
    fn nested_non_repository_does_not_inherit_parent_git_state() {
        let parent = tempfile::tempdir().expect("parent");
        git_init(parent.path());
        let nested = parent.path().join("different-project");
        fs::create_dir(&nested).expect("nested project");
        assert!(!is_selected_worktree_root(&nested));
    }

    #[test]
    fn ordinary_non_repository_has_no_git_state() {
        let project = tempfile::tempdir().expect("project");
        assert!(!is_selected_worktree_root(project.path()));
    }
}
