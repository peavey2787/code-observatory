use std::{
    fs::{self, OpenOptions},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::process::Command;

use observatory_domain::is_inspectable_project_path;
use observatory_guard::{ProjectWriteLease, acquire_write_lease};
use observatory_project_state::ensure_project_state;

use crate::app::ObservatoryApp;

static TRASH_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub(crate) struct TrashRecord {
    pub original: PathBuf,
    pub trashed: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CreateKind {
    File,
    Directory,
}

impl ObservatoryApp {
    pub(super) fn rename_project_path(
        &mut self,
        relative: &Path,
        new_name: &str,
    ) -> Result<PathBuf, String> {
        let root = self.project_root()?;
        let _lease = self.operation_lease(&root)?;
        let source = checked_source(&root, relative, false)?;
        let name = validate_new_name(new_name)?;
        let parent = source
            .parent()
            .ok_or_else(|| "The selected item has no parent directory.".to_owned())?;
        let destination = parent.join(name);
        reject_existing_destination(&destination)?;
        fs::rename(&source, &destination).map_err(|error| {
            format!(
                "Could not rename {} to {}: {error}",
                relative.display(),
                destination.display()
            )
        })?;
        let new_relative = destination
            .strip_prefix(&root)
            .map_err(|_| "Renamed item escaped the project boundary.".to_owned())?
            .to_path_buf();
        self.request_scan();
        Ok(new_relative)
    }

    pub(super) fn create_project_item(
        &mut self,
        directory: &Path,
        name: &str,
        kind: CreateKind,
    ) -> Result<PathBuf, String> {
        let root = self.project_root()?;
        let _lease = self.operation_lease(&root)?;
        let parent = checked_directory(&root, directory)?;
        let name = validate_new_name(name)?;
        let destination = parent.join(name);
        reject_existing_destination(&destination)?;
        match kind {
            CreateKind::File => {
                OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&destination)
                    .map_err(|error| {
                        format!("Could not create {}: {error}", destination.display())
                    })?;
            }
            CreateKind::Directory => fs::create_dir(&destination)
                .map_err(|error| format!("Could not create {}: {error}", destination.display()))?,
        }
        let relative = destination
            .strip_prefix(&root)
            .map_err(|_| "Created item escaped the project boundary.".to_owned())?
            .to_path_buf();
        self.request_scan();
        Ok(relative)
    }

    pub(super) fn move_cut_path(
        &mut self,
        source_relative: &Path,
        destination_directory: &Path,
    ) -> Result<PathBuf, String> {
        let root = self.project_root()?;
        let _lease = self.operation_lease(&root)?;
        let source = checked_source(&root, source_relative, false)?;
        let destination_parent = checked_directory(&root, destination_directory)?;
        let name = source
            .file_name()
            .ok_or_else(|| "The cut item has no file name.".to_owned())?;
        let destination = destination_parent.join(name);
        if destination == source {
            return Err("The item is already in this folder.".to_owned());
        }
        if source.is_dir() && destination.starts_with(&source) {
            return Err("A folder cannot be moved into itself.".to_owned());
        }
        reject_existing_destination(&destination)?;
        fs::rename(&source, &destination).map_err(|error| {
            format!(
                "Could not move {} into {}: {error}",
                source_relative.display(),
                destination_directory.display()
            )
        })?;
        let relative = destination
            .strip_prefix(&root)
            .map_err(|_| "Moved item escaped the project boundary.".to_owned())?
            .to_path_buf();
        self.request_scan();
        Ok(relative)
    }

    pub(super) fn trash_project_path(&mut self, relative: &Path) -> Result<TrashRecord, String> {
        let root = self.project_root()?;
        let _lease = self.operation_lease(&root)?;
        let source = checked_source(&root, relative, false)?;
        let paths = ensure_project_state(&root)
            .map_err(|error| format!("Could not open Observatory Trash: {error}"))?;
        let generation = trash_generation();
        let destination = paths.trash.join(generation).join(relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not prepare Observatory Trash: {error}"))?;
        }
        fs::rename(&source, &destination).map_err(|error| {
            format!(
                concat!(
                    "Could not move {} to Observatory Trash: {error}. ",
                    "The original item was left untouched."
                ),
                relative.display()
            )
        })?;
        self.request_scan();
        Ok(TrashRecord {
            original: relative.to_path_buf(),
            trashed: destination,
        })
    }

    pub(super) fn restore_trashed_path(&mut self, record: &TrashRecord) -> Result<PathBuf, String> {
        let root = self.project_root()?;
        let _lease = self.operation_lease(&root)?;
        let destination = checked_destination(&root, &record.original)?;
        reject_existing_destination(&destination)?;
        let trash_paths = ensure_project_state(&root)
            .map_err(|error| format!("Could not open Observatory Trash: {error}"))?;
        let canonical_trash = trash_paths
            .trash
            .canonicalize()
            .map_err(|error| format!("Could not resolve Observatory Trash: {error}"))?;
        let canonical_source = record
            .trashed
            .canonicalize()
            .map_err(|error| format!("The trashed item is no longer available: {error}"))?;
        if !canonical_source.starts_with(&canonical_trash) {
            return Err("Refusing to restore an item outside Observatory Trash.".to_owned());
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not restore parent folder: {error}"))?;
        }
        fs::rename(&canonical_source, &destination)
            .map_err(|error| format!("Could not restore {}: {error}", record.original.display()))?;
        self.request_scan();
        Ok(record.original.clone())
    }

    pub(super) fn reveal_project_path(&mut self, relative: &Path) -> Result<(), String> {
        let root = self.project_root()?;
        let path = checked_source(&root, relative, true)?;
        reveal_in_file_manager(&path)
    }

    fn project_root(&self) -> Result<PathBuf, String> {
        self.root
            .clone()
            .ok_or_else(|| "No project is open.".to_owned())
    }

    fn operation_lease(&self, root: &Path) -> Result<Option<ProjectWriteLease>, String> {
        if self.exclusive_lease.is_some() {
            return Ok(None);
        }
        acquire_write_lease(root)
            .map(Some)
            .map_err(|error| {
                format!(
                    "Another editor or agent currently holds the project write lease: {error}"
                )
            })
    }
}

pub(super) fn checked_source(
    root: &Path,
    relative: &Path,
    allow_root: bool,
) -> Result<PathBuf, String> {
    validate_relative(relative, allow_root)?;
    let joined = root.join(relative);
    let metadata = fs::symlink_metadata(&joined)
        .map_err(|error| format!("Could not inspect {}: {error}", relative.display()))?;
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "File management operations on symlinks are disabled: {}",
            relative.display()
        ));
    }
    let canonical = joined
        .canonicalize()
        .map_err(|error| format!("Could not resolve {}: {error}", relative.display()))?;
    if !canonical.starts_with(root) {
        return Err(format!(
            "Refusing to manage a path outside the project: {}",
            relative.display()
        ));
    }
    Ok(canonical)
}

fn checked_directory(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    let path = checked_source(root, relative, true)?;
    if !path.is_dir() {
        return Err(format!("{} is not a folder.", relative.display()));
    }
    Ok(path)
}

fn checked_destination(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    validate_relative(relative, false)?;
    let parent_relative = relative.parent().unwrap_or_else(|| Path::new(""));
    let parent = checked_directory(root, parent_relative)?;
    let name = relative
        .file_name()
        .ok_or_else(|| "Destination has no file name.".to_owned())?;
    Ok(parent.join(name))
}

fn validate_relative(path: &Path, allow_root: bool) -> Result<(), String> {
    if (allow_root && path.as_os_str().is_empty()) || is_inspectable_project_path(path) {
        return Ok(());
    }
    Err(format!("Invalid project-relative path: {}", path.display()))
}

fn validate_new_name(name: &str) -> Result<&str, String> {
    let trimmed = name.trim();
    let path = Path::new(trimmed);
    let mut components = path.components();
    let valid = !trimmed.is_empty()
        && matches!(components.next(), Some(Component::Normal(_)))
        && components.next().is_none()
        && trimmed != ".observatory"
        && !trimmed.starts_with(".code-observatory-write-");
    if !valid {
        return Err(
            concat!(
                "Enter one file or folder name without slashes, parent traversal, ",
                "or reserved Observatory names."
            )
            .to_owned(),
        );
    }
    Ok(trimmed)
}

fn reject_existing_destination(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Err(format!("Refusing to overwrite existing path {}.", path.display()));
    }
    Ok(())
}

fn trash_generation() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let sequence = TRASH_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{nanos}-{}-{sequence}", std::process::id())
}

#[cfg(target_os = "linux")]
fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    let directory = if path.is_dir() {
        path
    } else {
        path.parent().unwrap_or(path)
    };
    Command::new("xdg-open")
        .arg(directory)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not open the system file manager: {error}"))
}

#[cfg(target_os = "macos")]
fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not reveal the item in Finder: {error}"))
}

#[cfg(target_os = "windows")]
fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not reveal the item in Explorer: {error}"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn reveal_in_file_manager(_path: &Path) -> Result<(), String> {
    Err("Opening the system file manager is not supported on this platform.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{trash_generation, validate_new_name, validate_relative};
    use std::path::Path;

    #[test]
    fn relative_paths_reject_escape_and_absolute_inputs() {
        assert!(validate_relative(Path::new("src/lib.rs"), false).is_ok());
        assert!(validate_relative(Path::new(""), true).is_ok());
        assert!(validate_relative(Path::new(""), false).is_err());
        assert!(validate_relative(Path::new("../outside"), false).is_err());
        assert!(validate_relative(Path::new("/tmp/outside"), false).is_err());
    }

    #[test]
    fn names_reject_reserved_and_multi_component_values() {
        assert_eq!(validate_new_name(" module.rs ").expect("valid name"), "module.rs");
        assert!(validate_new_name("").is_err());
        assert!(validate_new_name("nested/file.rs").is_err());
        assert!(validate_new_name(".observatory").is_err());
        assert!(validate_new_name(".code-observatory-write-1").is_err());
    }

    #[test]
    fn trash_generations_are_unique() {
        assert_ne!(trash_generation(), trash_generation());
    }
}
