use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    time::SystemTime,
};

use anyhow::{Context, Result, bail};
use chrono::Utc;
use observatory_project_state::ensure_project_state;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{ProjectWriteLease, acquire_write_lease};

#[derive(Debug, Error)]
#[error("file changed after it was opened: expected {expected}, found {actual}")]
pub struct ConcurrentEdit {
    pub expected: String,
    pub actual: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafeWriteReceipt {
    pub path: PathBuf,
    pub previous_hash: String,
    pub new_hash: String,
    pub backup: Option<PathBuf>,
    pub written_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, Copy)]
enum WriteScope {
    Project,
    ObservatoryState,
}

pub fn hash_file(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

pub fn safe_write(
    root: &Path,
    path: &Path,
    expected_hash: &str,
    content: &[u8],
    backup_generations: usize,
) -> Result<SafeWriteReceipt> {
    let lease = acquire_write_lease(root)?;
    safe_write_with_lease(root, path, expected_hash, content, backup_generations, &lease)
}

pub fn safe_write_with_lease(
    root: &Path,
    path: &Path,
    expected_hash: &str,
    content: &[u8],
    backup_generations: usize,
    lease: &ProjectWriteLease,
) -> Result<SafeWriteReceipt> {
    safe_write_scoped(
        root,
        path,
        expected_hash,
        content,
        backup_generations,
        lease,
        WriteScope::Project,
    )
}

pub fn safe_write_observatory_state(
    root: &Path,
    path: &Path,
    expected_hash: &str,
    content: &[u8],
    backup_generations: usize,
) -> Result<SafeWriteReceipt> {
    let lease = acquire_write_lease(root)?;
    safe_write_observatory_state_with_lease(
        root,
        path,
        expected_hash,
        content,
        backup_generations,
        &lease,
    )
}

pub fn safe_write_observatory_state_with_lease(
    root: &Path,
    path: &Path,
    expected_hash: &str,
    content: &[u8],
    backup_generations: usize,
    lease: &ProjectWriteLease,
) -> Result<SafeWriteReceipt> {
    safe_write_scoped(
        root,
        path,
        expected_hash,
        content,
        backup_generations,
        lease,
        WriteScope::ObservatoryState,
    )
}

fn safe_write_scoped(
    root: &Path,
    path: &Path,
    expected_hash: &str,
    content: &[u8],
    backup_generations: usize,
    lease: &ProjectWriteLease,
    scope: WriteScope,
) -> Result<SafeWriteReceipt> {
    let canonical_root = root.canonicalize().context("canonicalize project root")?;
    let state = ensure_project_state(&canonical_root)?;
    let expected_lease = state
        .write_lock
        .canonicalize()
        .context("canonicalize expected project write lease")?;
    let actual_lease = lease.path().canonicalize().context("canonicalize project write lease")?;
    if actual_lease != expected_lease {
        bail!("project write lease belongs to a different project");
    }

    let permitted_root = match scope {
        WriteScope::Project => canonical_root,
        WriteScope::ObservatoryState => state.directory.canonicalize()?,
    };
    let parent = path.parent().context("target path has no parent")?;
    let canonical_parent = parent.canonicalize().context("canonicalize target parent")?;
    if !canonical_parent.starts_with(&permitted_root) {
        bail!("refusing to write outside the permitted boundary: {}", path.display());
    }
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        bail!("refusing to replace a symbolic link: {}", path.display());
    }

    let metadata = fs::metadata(path)?;
    let original_permissions = metadata.permissions();
    let previous_hash = hash_file(path)?;
    if previous_hash != expected_hash {
        return Err(ConcurrentEdit {
            expected: expected_hash.to_owned(),
            actual: previous_hash,
        }
        .into());
    }

    let relative = path.strip_prefix(&permitted_root).unwrap_or(path);
    let scope_name = match scope {
        WriteScope::Project => "project",
        WriteScope::ObservatoryState => "settings",
    };
    let backup = create_backup(&state.backups, scope_name, relative, path)?;
    let file_name = path.file_name().and_then(|value| value.to_str()).unwrap_or("file");
    let temporary = canonical_parent.join(format!(
        ".code-observatory-write-{}-{file_name}.tmp",
        uuid::Uuid::new_v4()
    ));
    let mut temp_file = OpenOptions::new().create_new(true).write(true).open(&temporary)?;
    temp_file.set_permissions(original_permissions)?;
    temp_file.write_all(content)?;
    temp_file.flush()?;
    temp_file.sync_all()?;

    let rechecked_hash = hash_file(path)?;
    if rechecked_hash != expected_hash {
        let _ = fs::remove_file(&temporary);
        return Err(ConcurrentEdit {
            expected: expected_hash.to_owned(),
            actual: rechecked_hash,
        }
        .into());
    }

    replace_file(&temporary, path)?;
    sync_directory(&canonical_parent)?;
    prune_backups(&state.backups, backup_generations)?;

    Ok(SafeWriteReceipt {
        path: relative.to_path_buf(),
        previous_hash: expected_hash.to_owned(),
        new_hash: blake3::hash(content).to_hex().to_string(),
        backup,
        written_at: Utc::now(),
    })
}

fn create_backup(
    backup_root: &Path,
    scope: &str,
    relative: &Path,
    source: &Path,
) -> Result<Option<PathBuf>> {
    if !source.exists() {
        return Ok(None);
    }
    let stamp = format!(
        "{}-{}",
        Utc::now().format("%Y%m%dT%H%M%S%.3fZ"),
        uuid::Uuid::new_v4()
    );
    let backup = backup_root.join(stamp).join(scope).join(relative);
    if let Some(parent) = backup.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, &backup).with_context(|| format!("backup {}", source.display()))?;
    Ok(Some(backup))
}

#[cfg(unix)]
fn replace_file(temporary: &Path, target: &Path) -> Result<()> {
    fs::rename(temporary, target).with_context(|| format!("atomically replace {}", target.display()))
}

#[cfg(not(unix))]
fn replace_file(temporary: &Path, target: &Path) -> Result<()> {
    let rollback = target.with_extension("observatory-rollback");
    fs::rename(target, &rollback)?;
    match fs::rename(temporary, target) {
        Ok(()) => {
            let _ = fs::remove_file(rollback);
            Ok(())
        }
        Err(error) => {
            let _ = fs::rename(rollback, target);
            Err(error).context("replace target with rollback protection")
        }
    }
}

fn sync_directory(path: &Path) -> Result<()> {
    File::open(path)?.sync_all().context("sync containing directory")
}

fn prune_backups(directory: &Path, keep: usize) -> Result<()> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Ok(());
    };
    let mut generations = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| {
            let modified = entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (modified, entry.path())
        })
        .collect::<Vec<_>>();
    generations.sort_by_key(|(modified, _)| *modified);
    let remove_count = generations.len().saturating_sub(keep);
    for (_, path) in generations.into_iter().take(remove_count) {
        fs::remove_dir_all(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_optimistic_concurrency_conflict_without_project_metadata() {
        let temp = tempfile::tempdir().expect("temp directory");
        let path = temp.path().join("sample.rs");
        fs::write(&path, "one").expect("initial file");
        let hash = hash_file(&path).expect("hash");
        fs::write(&path, "two").expect("external edit");
        let error = safe_write(temp.path(), &path, &hash, b"three", 5).expect_err("must conflict");
        assert!(error.to_string().contains("file changed"));
        assert_eq!(fs::read_to_string(path).expect("file remains"), "two");
        assert!(!temp.path().join(".observatory").exists());
    }

    #[cfg(unix)]
    #[test]
    fn preserves_executable_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().expect("temp directory");
        let path = temp.path().join("script.sh");
        fs::write(&path, "one").expect("initial file");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o750)).expect("set mode");
        let hash = hash_file(&path).expect("hash");
        safe_write(temp.path(), &path, &hash, b"two", 5).expect("safe write");
        let mode = fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode, 0o750);
    }
}
