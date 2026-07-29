use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::AuditScopeKind;
use crate::LanguageKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuditScope {
    Snippet {
        label: String,
        language: LanguageKind,
        text: String,
    },
    File {
        path: PathBuf,
    },
    Folder {
        path: PathBuf,
    },
    SelectedNodes {
        paths: Vec<PathBuf>,
    },
    Repository,
}

impl AuditScope {
    #[must_use]
    pub const fn kind(&self) -> AuditScopeKind {
        match self {
            Self::Snippet { .. } => AuditScopeKind::Snippet,
            Self::File { .. } => AuditScopeKind::File,
            Self::Folder { .. } => AuditScopeKind::Folder,
            Self::SelectedNodes { .. } => AuditScopeKind::SelectedNodes,
            Self::Repository => AuditScopeKind::Repository,
        }
    }

    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Snippet { label, .. } => label.clone(),
            Self::File { path } | Self::Folder { path } => {
                if path.as_os_str().is_empty() {
                    "Project root".to_owned()
                } else {
                    path.display().to_string()
                }
            }
            Self::SelectedNodes { paths } => format!("{} selected items", paths.len()),
            Self::Repository => "Repository".to_owned(),
        }
    }
}
