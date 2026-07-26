use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}};

use anyhow::Result;
use observatory_domain::{TemporalCoupling, is_inspectable_project_path};

use crate::command::git;

pub(crate) fn temporal_coupling(
    root: &Path,
    commit_limit: usize,
    minimum_shared_commits: usize,
    threshold: f32,
) -> Result<Vec<TemporalCoupling>> {
    let text = git(
        root,
        &[
            "log",
            &format!("-n{commit_limit}"),
            "--format=@@@COMMIT@@@",
            "--name-only",
            "--no-renames",
        ],
    )?;
    let commits = parse_commits(&text);
    let mut file_commits: HashMap<PathBuf, usize> = HashMap::new();
    let mut pairs: HashMap<(PathBuf, PathBuf), usize> = HashMap::new();
    for files in commits {
        for file in &files {
            *file_commits.entry(file.clone()).or_default() += 1;
        }
        let mut ordered = files.into_iter().collect::<Vec<_>>();
        ordered.sort();
        for left_index in 0..ordered.len() {
            for right_index in (left_index + 1)..ordered.len() {
                *pairs.entry((ordered[left_index].clone(), ordered[right_index].clone())).or_default() += 1;
            }
        }
    }
    let mut output = pairs
        .into_iter()
        .filter_map(|((left, right), shared_commits)| {
            if shared_commits < minimum_shared_commits {
                return None;
            }
            let left_commits = file_commits.get(&left).copied().unwrap_or_default();
            let right_commits = file_commits.get(&right).copied().unwrap_or_default();
            let coupling = shared_commits as f32 / left_commits.min(right_commits).max(1) as f32;
            (coupling >= threshold).then_some(TemporalCoupling {
                left,
                right,
                shared_commits,
                left_commits,
                right_commits,
                coupling,
            })
        })
        .collect::<Vec<_>>();
    output.sort_by(|left, right| right.coupling.total_cmp(&left.coupling).then_with(|| right.shared_commits.cmp(&left.shared_commits)));
    output.truncate(500);
    Ok(output)
}

fn parse_commits(text: &str) -> Vec<HashSet<PathBuf>> {
    let mut commits = Vec::new();
    let mut current = HashSet::new();
    for line in text.lines() {
        if line == "@@@COMMIT@@@" {
            if !current.is_empty() {
                commits.push(std::mem::take(&mut current));
            }
        } else if !line.trim().is_empty() {
            let path = PathBuf::from(line.trim());
            if is_inspectable_project_path(&path) {
                current.insert(path);
            }
        }
    }
    if !current.is_empty() {
        commits.push(current);
    }
    commits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_commit_file_sets() {
        let commits = parse_commits("@@@COMMIT@@@\na.rs\nb.rs\n@@@COMMIT@@@\na.rs\n");
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].len(), 2);
    }
}
