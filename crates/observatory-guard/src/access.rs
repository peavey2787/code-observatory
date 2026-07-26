use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use fs2::FileExt;
use observatory_domain::AgentAccessMode;
use observatory_project_state::ensure_project_state;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessState {
    pub mode: AgentAccessMode,
    pub generation: u64,
    pub updated_at: DateTime<Utc>,
    pub note: String,
}

impl Default for AccessState {
    fn default() -> Self {
        Self {
            mode: AgentAccessMode::ObserveOnly,
            generation: 0,
            updated_at: Utc::now(),
            note: "Agents may inspect but must not write.".to_owned(),
        }
    }
}

#[derive(Debug)]
pub struct ProjectWriteLease {
    file: File,
    path: PathBuf,
}

impl ProjectWriteLease {
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ProjectWriteLease {
    fn drop(&mut self) {
        let _ = fs2::FileExt::unlock(&self.file);
    }
}

pub fn acquire_write_lease(root: &Path) -> Result<ProjectWriteLease> {
    let paths = ensure_project_state(root)?;
    let parent = paths.write_lock.parent().context("write lock has no parent")?;
    fs::create_dir_all(parent)?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&paths.write_lock)?;
    file.try_lock_exclusive().with_context(|| {
        format!(
            "project write lease is already held at {}; another editor or agent may be writing",
            paths.write_lock.display()
        )
    })?;
    Ok(ProjectWriteLease {
        file,
        path: paths.write_lock,
    })
}

pub fn initialize_access(root: &Path, default_mode: AgentAccessMode) -> Result<AccessState> {
    let paths = ensure_project_state(root)?;
    if paths.access_state.exists() {
        return read_access(root);
    }
    let state = AccessState {
        mode: default_mode,
        generation: 0,
        updated_at: Utc::now(),
        note: mode_note(default_mode).to_owned(),
    };
    if create_initial_state(&paths.access_state, &state)? {
        Ok(state)
    } else {
        read_access(root)
    }
}

const fn mode_note(mode: AgentAccessMode) -> &'static str {
    match mode {
        AgentAccessMode::ObserveOnly => "Agents may inspect but must not write.",
        AgentAccessMode::Cooperative => {
            "Wrapped write sessions share the project lease; integrations should use optimistic hash checks."
        }
        AgentAccessMode::Locked => "Wrapped agent sessions are denied.",
    }
}

pub fn read_access(root: &Path) -> Result<AccessState> {
    let paths = ensure_project_state(root)?;
    if !paths.access_state.exists() {
        return initialize_access(root, AgentAccessMode::ObserveOnly);
    }
    let text = fs::read_to_string(&paths.access_state)?;
    serde_json::from_str(&text).context("parse agent access state")
}

pub fn set_access(
    root: &Path,
    mode: AgentAccessMode,
    note: impl Into<String>,
) -> Result<AccessState> {
    let paths = ensure_project_state(root)?;
    let previous = read_access(root).unwrap_or_default();
    let state = AccessState {
        mode,
        generation: previous.generation.saturating_add(1),
        updated_at: Utc::now(),
        note: note.into(),
    };
    write_state(&paths.access_state, &state)?;
    Ok(state)
}

fn create_initial_state(path: &Path, state: &AccessState) -> Result<bool> {
    let parent = path.parent().context("access state path has no parent")?;
    fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".agent-access-initial-{}.tmp", uuid::Uuid::new_v4()));
    write_temporary(&temporary, state)?;
    let created = match fs::hard_link(&temporary, path) {
        Ok(()) => true,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => false,
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            return Err(error).with_context(|| format!("create {}", path.display()));
        }
    };
    let _ = fs::remove_file(&temporary);
    sync_directory(parent)?;
    Ok(created)
}

fn write_state(path: &Path, state: &AccessState) -> Result<()> {
    let parent = path.parent().context("access state path has no parent")?;
    fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".agent-access-{}.tmp", uuid::Uuid::new_v4()));
    write_temporary(&temporary, state)?;
    replace_file(&temporary, path)?;
    sync_directory(parent)
}

fn write_temporary(path: &Path, state: &AccessState) -> Result<()> {
    let text = serde_json::to_vec_pretty(state)?;
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    file.write_all(&text)?;
    file.flush()?;
    file.sync_all()?;
    Ok(())
}

#[cfg(unix)]
fn replace_file(temporary: &Path, target: &Path) -> Result<()> {
    fs::rename(temporary, target).with_context(|| format!("replace {}", target.display()))
}

#[cfg(not(unix))]
fn replace_file(temporary: &Path, target: &Path) -> Result<()> {
    let rollback = target.with_extension("observatory-access-rollback");
    if target.exists() {
        fs::rename(target, &rollback)?;
    }
    match fs::rename(temporary, target) {
        Ok(()) => {
            let _ = fs::remove_file(rollback);
            Ok(())
        }
        Err(error) => {
            if rollback.exists() {
                let _ = fs::rename(rollback, target);
            }
            Err(error).context("replace agent access state with rollback protection")
        }
    }
}

#[cfg(unix)]
fn sync_directory(path: &Path) -> Result<()> {
    File::open(path)?.sync_all().context("sync access-state directory")
}

#[cfg(not(unix))]
fn sync_directory(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialization_does_not_touch_or_overwrite_the_project() {
        let temp = tempfile::tempdir().expect("temp directory");
        let first = initialize_access(temp.path(), AgentAccessMode::Cooperative)
            .expect("initialize cooperative state");
        let second = initialize_access(temp.path(), AgentAccessMode::ObserveOnly)
            .expect("read existing state");
        assert_eq!(first.mode, AgentAccessMode::Cooperative);
        assert_eq!(second.mode, AgentAccessMode::Cooperative);
        assert!(!temp.path().join(".observatory").exists());
    }
}
