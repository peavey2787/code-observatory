use std::{env, fmt::Write as _, fs, path::{Path, PathBuf}};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct ProjectStatePaths {
    pub project_root: PathBuf,
    pub directory: PathBuf,
    pub basic_config: PathBuf,
    pub advanced_config: PathBuf,
    pub settings: PathBuf,
    pub access_state: PathBuf,
    pub write_lock: PathBuf,
    pub backups: PathBuf,
    pub trash: PathBuf,
    pub structure_locks: PathBuf,
    pub metrics_history: PathBuf,
    pub validation_cache: PathBuf,
    pub agent_policy: PathBuf,
    metadata: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
struct ProjectMetadata {
    canonical_root: PathBuf,
}

pub fn project_state_paths(root: &Path) -> Result<ProjectStatePaths> {
    let canonical_root = root
        .canonicalize()
        .with_context(|| format!("canonicalize project {}", root.display()))?;
    let base = validated_state_home(&canonical_root)?;
    Ok(project_state_paths_in(&canonical_root, &base))
}

pub fn ensure_project_state(root: &Path) -> Result<ProjectStatePaths> {
    let paths = project_state_paths(root)?;
    fs::create_dir_all(&paths.directory)?;
    fs::create_dir_all(&paths.backups)?;
    fs::create_dir_all(&paths.trash)?;
    fs::create_dir_all(&paths.structure_locks)?;
    fs::create_dir_all(&paths.validation_cache)?;
    validate_or_create_metadata(&paths)?;
    Ok(paths)
}

fn validated_state_home(canonical_root: &Path) -> Result<PathBuf> {
    let base = state_home()?;
    if !base.is_absolute() {
        bail!("the Code Observatory state directory must be an absolute path");
    }
    fs::create_dir_all(&base)
        .with_context(|| format!("create state directory {}", base.display()))?;
    let canonical_base = base
        .canonicalize()
        .with_context(|| format!("canonicalize state directory {}", base.display()))?;
    validate_state_boundary(canonical_root, &canonical_base)?;
    Ok(canonical_base)
}

fn validate_state_boundary(canonical_root: &Path, canonical_base: &Path) -> Result<()> {
    if canonical_base.starts_with(canonical_root) {
        bail!(
            "refusing to store Code Observatory state inside the inspected project: {}",
            canonical_base.display()
        );
    }
    Ok(())
}

fn state_home() -> Result<PathBuf> {
    if let Some(path) = env::var_os("CODE_OBSERVATORY_STATE_HOME") {
        return Ok(PathBuf::from(path));
    }
    if let Some(path) = env::var_os("XDG_STATE_HOME") {
        return Ok(PathBuf::from(path));
    }
    if let Some(home) = env::var_os("HOME") {
        return Ok(PathBuf::from(home).join(".local/state"));
    }
    bail!("HOME, XDG_STATE_HOME, and CODE_OBSERVATORY_STATE_HOME are unavailable")
}

fn project_state_paths_in(root: &Path, base: &Path) -> ProjectStatePaths {
    let digest = Sha256::digest(root.as_os_str().as_encoded_bytes());
    let mut key = String::with_capacity(20);
    for byte in digest.iter().take(10) {
        write!(&mut key, "{byte:02x}").expect("writing to a String cannot fail");
    }
    let directory = base.join("code-observatory/projects").join(key);
    ProjectStatePaths {
        project_root: root.to_path_buf(),
        basic_config: directory.join("config.toml"),
        advanced_config: directory.join("advanced.toml"),
        settings: directory.join("project-settings.json"),
        access_state: directory.join("control/agent-access.json"),
        write_lock: directory.join("control/project-write.lock"),
        backups: directory.join("backups"),
        trash: directory.join("trash"),
        structure_locks: directory.join("structure-locks"),
        metrics_history: directory.join("cache/metrics.jsonl"),
        validation_cache: directory.join("cache/validation"),
        agent_policy: directory.join("AGENT_POLICY.md"),
        metadata: directory.join("project.json"),
        directory,
    }
}

fn validate_or_create_metadata(paths: &ProjectStatePaths) -> Result<()> {
    if paths.metadata.exists() {
        let metadata: ProjectMetadata = serde_json::from_slice(&fs::read(&paths.metadata)?)
            .context("parse project-state identity")?;
        if metadata.canonical_root != paths.project_root {
            bail!(
                "project-state identity collision: {} belongs to {}",
                paths.directory.display(),
                metadata.canonical_root.display()
            );
        }
        return Ok(());
    }
    let parent = paths.metadata.parent().context("project metadata has no parent")?;
    fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".project-{}.tmp", uuid::Uuid::new_v4()));
    fs::write(
        &temporary,
        serde_json::to_vec_pretty(&ProjectMetadata {
            canonical_root: paths.project_root.clone(),
        })?,
    )?;
    match fs::rename(&temporary, &paths.metadata) {
        Ok(()) => Ok(()),
        Err(_error) if paths.metadata.exists() => {
            let _ = fs::remove_file(temporary);
            validate_or_create_metadata(paths)
        }
        Err(error) => Err(error).with_context(|| format!("write {}", paths.metadata.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_is_external_and_stable_for_a_project() {
        let project = tempfile::tempdir().expect("project");
        let state = tempfile::tempdir().expect("state");
        let canonical = project.path().canonicalize().expect("canonical project");
        let first = project_state_paths_in(&canonical, state.path());
        let second = project_state_paths_in(&canonical, state.path());
        assert_eq!(first.directory, second.directory);
        assert_eq!(first.trash, first.directory.join("trash"));
        assert!(!first.directory.starts_with(&canonical));
    }

    #[test]
    fn different_projects_have_distinct_state_directories() {
        let first_project = tempfile::tempdir().expect("first project");
        let second_project = tempfile::tempdir().expect("second project");
        let state = tempfile::tempdir().expect("state");
        let first = project_state_paths_in(
            &first_project.path().canonicalize().expect("canonical first"),
            state.path(),
        );
        let second = project_state_paths_in(
            &second_project.path().canonicalize().expect("canonical second"),
            state.path(),
        );
        assert_ne!(first.directory, second.directory);
    }

    #[test]
    fn state_home_inside_project_is_rejected() {
        let project = tempfile::tempdir().expect("project");
        let canonical = project.path().canonicalize().expect("canonical project");
        let state_inside_project = canonical.join("state");
        fs::create_dir_all(&state_inside_project).expect("state directory");
        let canonical_state = state_inside_project.canonicalize().expect("canonical state");
        let error = validate_state_boundary(&canonical, &canonical_state)
            .expect_err("state inside project must be rejected");
        assert!(error.to_string().contains("inside the inspected project"));
    }
}
