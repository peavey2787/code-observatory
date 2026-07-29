use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
};

use observatory_domain::{
    Confidence, FileId, ProjectEntryKind, ProjectSnapshot,
};

use super::model::{
    VisualDepthContext, VisualEdge, VisualGraph, VisualNode, VisualNodeKind,
};

#[derive(Default)]
pub(crate) struct TopologyCache {
    snapshot_key: String,
    children: BTreeMap<PathBuf, Vec<DirectChild>>,
    indexed_files: HashMap<PathBuf, FileId>,
    details: HashMap<PathBuf, String>,
    directories_with_children: HashSet<PathBuf>,
}

impl TopologyCache {
    pub fn build(
        &mut self,
        snapshot: &ProjectSnapshot,
        focus: &Path,
        expanded_directories: &BTreeSet<PathBuf>,
        search: &str,
    ) -> VisualGraph {
        self.ensure(snapshot);
        TopologyIndex {
            snapshot,
            children: &self.children,
            indexed_files: &self.indexed_files,
            details: &self.details,
            directories_with_children: &self.directories_with_children,
        }
        .build(focus, expanded_directories, search)
    }

    pub fn expandable_under(
        &mut self,
        snapshot: &ProjectSnapshot,
        roots: &[PathBuf],
    ) -> BTreeSet<PathBuf> {
        self.ensure(snapshot);
        TopologyIndex {
            snapshot,
            children: &self.children,
            indexed_files: &self.indexed_files,
            details: &self.details,
            directories_with_children: &self.directories_with_children,
        }
        .expandable_under(roots)
    }

    fn ensure(&mut self, snapshot: &ProjectSnapshot) {
        let snapshot_key = format!(
            "{}:{}:{}:{}",
            snapshot.root.display(),
            snapshot.captured_at,
            snapshot.project_entries.len(),
            snapshot.files.len(),
        );
        if self.snapshot_key != snapshot_key {
            self.rebuild(snapshot, snapshot_key);
        }
    }

    fn rebuild(&mut self, snapshot: &ProjectSnapshot, snapshot_key: String) {
        self.indexed_files = snapshot
            .files
            .iter()
            .map(|file| (file.relative_path.clone(), file.id.clone()))
            .collect();
        let source_details = snapshot
            .files
            .iter()
            .map(|file| {
                (
                    file.relative_path.clone(),
                    format!(
                        "{} · {} lines",
                        file.language.display_name(),
                        file.total_lines,
                    ),
                )
            })
            .collect::<HashMap<_, _>>();

        self.children.clear();
        for entry in &snapshot.project_entries {
            let parent = entry
                .relative_path
                .parent()
                .map_or_else(PathBuf::new, Path::to_path_buf);
            self.children.entry(parent).or_default().push(DirectChild {
                path: entry.relative_path.clone(),
                kind: entry.kind,
                file_id: self.indexed_files.get(&entry.relative_path).cloned(),
            });
        }
        for entries in self.children.values_mut() {
            entries.sort_by(|left, right| {
                kind_rank(left.kind)
                    .cmp(&kind_rank(right.kind))
                    .then_with(|| left.path.cmp(&right.path))
            });
        }
        self.directories_with_children = self
            .children
            .iter()
            .filter(|(_, children)| !children.is_empty())
            .map(|(parent, _)| parent.clone())
            .collect();
        self.details = snapshot
            .project_entries
            .iter()
            .map(|entry| {
                let detail = match entry.kind {
                    ProjectEntryKind::Directory => {
                        if self.directories_with_children.contains(&entry.relative_path) {
                            "folder · click to expand or collapse".to_owned()
                        } else {
                            "folder · empty".to_owned()
                        }
                    }
                    ProjectEntryKind::File => source_details
                        .get(&entry.relative_path)
                        .cloned()
                        .unwrap_or_else(|| {
                            format!("file · {} bytes · not source-indexed", entry.size_bytes)
                        }),
                };
                (entry.relative_path.clone(), detail)
            })
            .collect();
        self.snapshot_key = snapshot_key;
    }
}

#[cfg(test)]
pub(crate) fn build(
    snapshot: &ProjectSnapshot,
    focus: &Path,
    expanded_directories: &BTreeSet<PathBuf>,
    search: &str,
) -> VisualGraph {
    TopologyCache::default().build(snapshot, focus, expanded_directories, search)
}

#[cfg(test)]
pub(crate) fn all_expandable_directories(
    snapshot: &ProjectSnapshot,
    focus: &Path,
) -> BTreeSet<PathBuf> {
    TopologyCache::default().expandable_under(snapshot, &[focus.to_path_buf()])
}

#[cfg(test)]
pub(crate) fn maximum_depth(snapshot: &ProjectSnapshot, focus: &Path) -> usize {
    snapshot
        .project_entries
        .iter()
        .filter_map(|entry| entry.relative_path.strip_prefix(focus).ok())
        .map(|relative| relative.components().count())
        .max()
        .unwrap_or(1)
        .max(1)
}

struct TopologyIndex<'a> {
    snapshot: &'a ProjectSnapshot,
    children: &'a BTreeMap<PathBuf, Vec<DirectChild>>,
    indexed_files: &'a HashMap<PathBuf, FileId>,
    details: &'a HashMap<PathBuf, String>,
    directories_with_children: &'a HashSet<PathBuf>,
}

impl TopologyIndex<'_> {
    fn build(
        &self,
        focus: &Path,
        expanded_directories: &BTreeSet<PathBuf>,
        search: &str,
    ) -> VisualGraph {
        let visible_paths = self.visible_paths(search);
        let mut graph = self.graph_with_root(focus);
        let mut queue = VecDeque::new();
        if expanded_directories.contains(focus) {
            queue.push_back((focus.to_path_buf(), 2));
        }
        while let Some((parent, depth)) = queue.pop_front() {
            let children = self.direct_children(&parent, visible_paths.as_ref());
            if children.is_empty() {
                continue;
            }
            let section_id = child_section_id(&parent);
            graph.depth_contexts.push(depth_context(
                self.snapshot,
                section_id.clone(),
                depth,
                Some(parent.clone()),
                Some(path_id(&parent)),
                false,
                !children
                    .iter()
                    .any(|child| child.kind == ProjectEntryKind::Directory),
            ));
            for (index, child) in children.into_iter().enumerate() {
                let id = path_id(&child.path);
                let expandable = child.kind == ProjectEntryKind::Directory
                    && self.has_direct_children(&child.path);
                graph.nodes.push(VisualNode {
                    id: id.clone(),
                    label: file_name(&child.path),
                    detail: self.node_detail(&child.path, child.kind),
                    x: index as f32 * 250.0,
                    y: (depth.saturating_sub(1)) as f32 * 104.0,
                    kind: visual_kind(child.kind),
                    confidence: Confidence::Exact,
                    path: Some(child.path.clone()),
                    file_id: child.file_id.clone(),
                    symbol_id: None,
                    section_id: Some(section_id.clone()),
                    expandable,
                });
                graph.edges.push(VisualEdge {
                    id: None,
                    from: path_id(&parent),
                    to: id,
                    label: "contains".to_owned(),
                    confidence: Confidence::Exact,
                });
                if expandable && expanded_directories.contains(&child.path) {
                    queue.push_back((child.path.clone(), depth.saturating_add(1)));
                }
            }
        }
        graph
    }

    fn graph_with_root(&self, focus: &Path) -> VisualGraph {
        let mut graph = VisualGraph::default();
        let root_section = root_section_id(focus);
        let expandable = self.has_direct_children(focus);
        graph.nodes.push(VisualNode {
            id: path_id(focus),
            label: root_label(self.snapshot, focus),
            detail: if expandable {
                "project focus · click to expand".to_owned()
            } else {
                "project focus · no children".to_owned()
            },
            x: 0.0,
            y: 0.0,
            kind: if focus.as_os_str().is_empty() {
                VisualNodeKind::Project
            } else {
                VisualNodeKind::Directory
            },
            confidence: Confidence::Exact,
            path: Some(focus.to_path_buf()),
            file_id: None,
            symbol_id: None,
            section_id: Some(root_section.clone()),
            expandable,
        });
        graph.depth_contexts.push(depth_context(
            self.snapshot,
            root_section,
            1,
            Some(focus.to_path_buf()),
            None,
            true,
            !expandable,
        ));
        graph
    }

    fn direct_children(
        &self,
        parent: &Path,
        visible_paths: Option<&HashSet<PathBuf>>,
    ) -> Vec<&DirectChild> {
        self.children
            .get(parent)
            .into_iter()
            .flatten()
            .filter(|child| visible_paths.is_none_or(|paths| paths.contains(&child.path)))
            .collect()
    }

    fn has_direct_children(&self, path: &Path) -> bool {
        self.directories_with_children.contains(path)
    }

    fn expandable_under(&self, roots: &[PathBuf]) -> BTreeSet<PathBuf> {
        if roots.is_empty() {
            return BTreeSet::new();
        }
        self.children
            .iter()
            .filter(|(_, children)| !children.is_empty())
            .map(|(parent, _)| parent)
            .filter(|parent| {
                roots.iter().any(|root| {
                    root.as_os_str().is_empty()
                        || parent.as_path() == root.as_path()
                        || parent.starts_with(root)
                })
            })
            .cloned()
            .collect()
    }

    fn visible_paths(&self, search: &str) -> Option<HashSet<PathBuf>> {
        let query = search.trim().to_ascii_lowercase();
        if query.is_empty() {
            return None;
        }
        let symbol_matches = self
            .snapshot
            .symbols
            .iter()
            .filter(|symbol| symbol.name.to_ascii_lowercase().contains(&query))
            .map(|symbol| symbol.file_id.as_str())
            .collect::<HashSet<_>>();
        let mut visible = HashSet::new();
        for entry in &self.snapshot.project_entries {
            let path_match = entry
                .relative_path
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains(&query);
            let symbol_match = self
                .indexed_files
                .get(&entry.relative_path)
                .is_some_and(|id| symbol_matches.contains(id.as_str()));
            if !path_match && !symbol_match {
                continue;
            }
            let mut current = Some(entry.relative_path.as_path());
            while let Some(path) = current {
                visible.insert(path.to_path_buf());
                current = path.parent();
            }
        }
        Some(visible)
    }

    fn node_detail(&self, path: &Path, kind: ProjectEntryKind) -> String {
        self.details.get(path).cloned().unwrap_or_else(|| match kind {
            ProjectEntryKind::Directory => "folder".to_owned(),
            ProjectEntryKind::File => "file".to_owned(),
        })
    }
}

#[derive(Debug, Clone)]
struct DirectChild {
    path: PathBuf,
    kind: ProjectEntryKind,
    file_id: Option<FileId>,
}

fn kind_rank(kind: ProjectEntryKind) -> u8 {
    match kind {
        ProjectEntryKind::Directory => 0,
        ProjectEntryKind::File => 1,
    }
}

fn visual_kind(kind: ProjectEntryKind) -> VisualNodeKind {
    match kind {
        ProjectEntryKind::Directory => VisualNodeKind::Directory,
        ProjectEntryKind::File => VisualNodeKind::File,
    }
}

fn root_label(snapshot: &ProjectSnapshot, focus: &Path) -> String {
    if focus.as_os_str().is_empty() {
        snapshot
            .root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("project")
            .to_owned()
    } else {
        file_name(focus)
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("?")
        .to_owned()
}

fn path_id(path: &Path) -> String {
    format!("path:{}", path.to_string_lossy())
}

fn root_section_id(focus: &Path) -> String {
    format!("topology-root:{}", focus.to_string_lossy())
}

fn child_section_id(parent: &Path) -> String {
    format!("topology-children:{}", parent.to_string_lossy())
}

fn depth_context(
    snapshot: &ProjectSnapshot,
    id: String,
    depth: usize,
    folder_path: Option<PathBuf>,
    anchor_node_id: Option<String>,
    is_first_band: bool,
    terminal: bool,
) -> VisualDepthContext {
    let default_name = folder_path.as_deref().map_or_else(
        || "Depth".to_owned(),
        |path| {
            if is_first_band && path.as_os_str().is_empty() {
                "Root".to_owned()
            } else {
                root_label(snapshot, path)
            }
        },
    );
    let default_description = folder_path.as_deref().map_or_else(
        || "Project topology branch".to_owned(),
        |path| {
            if is_first_band {
                if path.as_os_str().is_empty() {
                    "Current project root".to_owned()
                } else {
                    format!("Focused folder · {}", path.display())
                }
            } else if path.as_os_str().is_empty() {
                format!("Contents of {}", root_label(snapshot, path))
            } else {
                format!("Contents of {}", path.display())
            }
        },
    );
    VisualDepthContext {
        id,
        y: (depth.saturating_sub(1) as f32 * 104.0).round() as i32,
        depth,
        folder_path,
        anchor_node_id,
        default_name,
        default_description,
        terminal,
    }
}

#[cfg(test)]
#[path = "support/topology_tests.rs"]
mod tests;
