use std::path::{Component, Path};

/// Returns true only for a normalized path that is relative to the inspected project.
#[must_use]
pub fn is_safe_project_relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && !path.is_absolute()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

/// Observatory-owned state and atomic-write scratch paths are never project data.
#[must_use]
pub fn is_observatory_owned_path(path: &Path) -> bool {
    path.components().any(|component| {
        matches!(component, Component::Normal(name) if {
            name == ".observatory"
                || name
                    .to_str()
                    .is_some_and(|name| name.starts_with(".code-observatory-"))
        })
    })
}

/// Central boundary predicate used by crawlers, Git analysis, and impact output.
#[must_use]
pub fn is_inspectable_project_path(path: &Path) -> bool {
    is_safe_project_relative_path(path) && !is_observatory_owned_path(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_owned_absolute_and_parent_paths() {
        assert!(is_inspectable_project_path(Path::new("src/main.rs")));
        assert!(!is_inspectable_project_path(Path::new(".observatory/cache/metrics.jsonl")));
        assert!(!is_inspectable_project_path(Path::new(
            "src/.code-observatory-write-123.tmp"
        )));
        assert!(!is_inspectable_project_path(Path::new("../other-project/file.rs")));
        assert!(!is_inspectable_project_path(Path::new("/tmp/other-project/file.rs")));
    }
}
