use std::{collections::HashMap, path::{Path, PathBuf}};

use anyhow::Result;
use observatory_domain::{
    ChangedLineRange, GitChange, GitChangeKind, GitSummary, PriorSymbolTouch,
    is_inspectable_project_path,
};
use observatory_languages::{detect_language, parse_source};

use crate::command::git;

pub(crate) fn read_summary(root: &Path, recent_limit: usize) -> Result<GitSummary> {
    let branch = git(root, &["branch", "--show-current"])
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let head = git(root, &["rev-parse", "--short=12", "HEAD"])
        .ok()
        .map(|value| value.trim().to_owned());
    let status_text = git(
        root,
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--",
            ".",
            ":(exclude).observatory/**",
            ":(glob,exclude)**/.observatory/**",
            ":(glob,exclude)**/.code-observatory-*",
        ],
    )?;
    let numstat = git(
        root,
        &[
            "diff",
            "--numstat",
            "HEAD",
            "--",
            ".",
            ":(exclude).observatory/**",
            ":(glob,exclude)**/.observatory/**",
            ":(glob,exclude)**/.code-observatory-*",
        ],
    )
    .unwrap_or_default();
    let counts = parse_numstat(&numstat);
    let diff = git(
        root,
        &[
            "diff",
            "--no-ext-diff",
            "--find-renames",
            "--unified=3",
            "HEAD",
            "--",
            ".",
            ":(exclude).observatory/**",
            ":(glob,exclude)**/.observatory/**",
            ":(glob,exclude)**/.code-observatory-*",
        ],
    )
    .unwrap_or_default();
    let (changed_ranges, removed_ranges) = parse_hunk_ranges(&diff);
    let changes = parse_status(&status_text, &counts, &changed_ranges, &removed_ranges);
    let prior_symbols_touched = read_prior_symbol_touches(root, &changes);
    let recent_commit_count = git(
        root,
        &["rev-list", "--count", &format!("--max-count={recent_limit}"), "HEAD"],
    )
    .ok()
    .and_then(|value| value.trim().parse().ok())
    .unwrap_or_default();
    Ok(GitSummary {
        available: true,
        branch,
        head,
        dirty: !changes.is_empty(),
        changes,
        prior_symbols_touched,
        diff,
        recent_commit_count,
    })
}

fn parse_status(
    text: &str,
    counts: &HashMap<PathBuf, (usize, usize)>,
    changed_ranges: &HashMap<PathBuf, Vec<ChangedLineRange>>,
    removed_ranges: &HashMap<PathBuf, Vec<ChangedLineRange>>,
) -> Vec<GitChange> {
    text.lines()
        .filter_map(|line| {
            if line.len() < 3 {
                return None;
            }
            let status = &line[..2];
            let path_text = line[3..].trim();
            let (old_path, path) = if let Some((old, new)) = path_text.split_once(" -> ") {
                (Some(PathBuf::from(unquote(old))), PathBuf::from(unquote(new)))
            } else {
                (None, PathBuf::from(unquote(path_text)))
            };
            if !is_inspectable_project_path(&path)
                || old_path
                    .as_ref()
                    .is_some_and(|path| !is_inspectable_project_path(path))
            {
                return None;
            }
            let kind = classify(status);
            let staged = status.as_bytes().first().is_some_and(|value| *value != b' ' && *value != b'?');
            let (additions, deletions) = counts.get(&path).copied().unwrap_or_default();
            Some(GitChange {
                changed_ranges: changed_ranges.get(&path).cloned().unwrap_or_default(),
                removed_ranges: removed_ranges
                    .get(old_path.as_ref().unwrap_or(&path))
                    .cloned()
                    .unwrap_or_default(),
                path,
                old_path,
                kind,
                staged,
                additions,
                deletions,
            })
        })
        .collect()
}

fn classify(status: &str) -> GitChangeKind {
    if status == "??" {
        GitChangeKind::Untracked
    } else if status.contains('U') || status == "AA" || status == "DD" {
        GitChangeKind::Conflicted
    } else if status.contains('R') {
        GitChangeKind::Renamed
    } else if status.contains('A') {
        GitChangeKind::Added
    } else if status.contains('D') {
        GitChangeKind::Deleted
    } else {
        GitChangeKind::Modified
    }
}

fn parse_numstat(text: &str) -> HashMap<PathBuf, (usize, usize)> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let additions = parts.next()?.parse().ok()?;
            let deletions = parts.next()?.parse().ok()?;
            let path = PathBuf::from(parts.next()?);
            Some((path, (additions, deletions)))
        })
        .collect()
}

fn parse_hunk_ranges(
    diff: &str,
) -> (
    HashMap<PathBuf, Vec<ChangedLineRange>>,
    HashMap<PathBuf, Vec<ChangedLineRange>>,
) {
    let mut changed: HashMap<PathBuf, Vec<ChangedLineRange>> = HashMap::new();
    let mut removed: HashMap<PathBuf, Vec<ChangedLineRange>> = HashMap::new();
    let mut old_path = None;
    let mut new_path = None;
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("--- ") {
            old_path = normalize_diff_path(path);
        } else if let Some(path) = line.strip_prefix("+++ ") {
            new_path = normalize_diff_path(path);
        } else if line.starts_with("@@") {
            if let Some((old_range, new_range)) = parse_hunk_header(line) {
                if let Some(path) = old_path.as_ref() {
                    removed.entry(path.clone()).or_default().push(old_range);
                }
                if let Some(path) = new_path.as_ref() {
                    changed.entry(path.clone()).or_default().push(new_range);
                }
            }
        }
    }
    (changed, removed)
}

fn normalize_diff_path(value: &str) -> Option<PathBuf> {
    if value == "/dev/null" {
        return None;
    }
    let value = value.trim_matches('"');
    let value = value
        .strip_prefix("a/")
        .or_else(|| value.strip_prefix("b/"))
        .unwrap_or(value);
    Some(PathBuf::from(value))
}

fn parse_hunk_header(line: &str) -> Option<(ChangedLineRange, ChangedLineRange)> {
    let header = line.split("@@").nth(1)?.trim();
    let mut parts = header.split_whitespace();
    let old = parse_range(parts.find(|part| part.starts_with('-'))?, '-')?;
    let new = parse_range(parts.find(|part| part.starts_with('+'))?, '+')?;
    Some((old, new))
}

fn parse_range(value: &str, prefix: char) -> Option<ChangedLineRange> {
    let range = value.trim_start_matches(prefix);
    let (start, count) = range.split_once(',').map_or((range, "1"), |parts| parts);
    Some(ChangedLineRange {
        start_line: start.parse().ok()?,
        line_count: count.parse().ok()?,
    })
}

fn read_prior_symbol_touches(root: &Path, changes: &[GitChange]) -> Vec<PriorSymbolTouch> {
    let mut output = Vec::new();
    for change in changes {
        if matches!(change.kind, GitChangeKind::Added | GitChangeKind::Untracked) {
            continue;
        }
        let historical_path = change.old_path.as_ref().unwrap_or(&change.path);
        let object = format!("HEAD:{}", historical_path.to_string_lossy());
        let Ok(source) = git(root, &["show", &object]) else {
            continue;
        };
        let language = detect_language(historical_path);
        let Ok(parsed) = parse_source(language, &source) else {
            continue;
        };
        for symbol in parsed.symbols {
            let touched = change.kind == GitChangeKind::Deleted
                || change.removed_ranges.iter().any(|range| {
                    let start = range.start_line;
                    let end = start.saturating_add(range.line_count.max(1).saturating_sub(1));
                    start <= symbol.range.end_line && end >= symbol.range.start_line
                });
            if touched {
                output.push(PriorSymbolTouch {
                    path: historical_path.clone(),
                    name: symbol.name,
                    kind: symbol.kind,
                    visibility: symbol.visibility,
                    range: symbol.range,
                    is_test: symbol.is_test || is_test_path(historical_path),
                });
            }
        }
    }
    output.sort_by(|left, right| left.path.cmp(&right.path).then_with(|| left.range.start_line.cmp(&right.range.start_line)));
    output.dedup_by(|left, right| left.path == right.path && left.name == right.name && left.range == right.range);
    output
}

fn is_test_path(path: &Path) -> bool {
    let value = path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    value.contains("/tests/")
        || value.starts_with("tests/")
        || value.contains("/test/")
        || value.ends_with("_test.rs")
        || value.ends_with("_test.py")
        || value.ends_with(".test.ts")
        || value.ends_with(".spec.ts")
        || value.ends_with(".test.tsx")
        || value.ends_with(".spec.tsx")
}

fn unquote(value: &str) -> String {
    value.trim_matches('"').replace("\\\"", "\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_porcelain_status() {
        let mut counts = HashMap::new();
        counts.insert(PathBuf::from("src/main.rs"), (3, 1));
        let ranges = HashMap::new();
        let changes = parse_status(" M src/main.rs\n?? notes.txt\n", &counts, &ranges, &ranges);
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].additions, 3);
        assert_eq!(changes[1].kind, GitChangeKind::Untracked);
    }

    #[test]
    fn ignores_observatory_owned_project_artifacts() {
        let counts = HashMap::new();
        let ranges = HashMap::new();
        let changes = parse_status(
            "?? .observatory/config.toml\n?? nested/.observatory/cache.jsonl\n M src/main.rs\n",
            &counts,
            &ranges,
            &ranges,
        );
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path, PathBuf::from("src/main.rs"));
    }

    #[test]
    fn parses_old_and_new_hunk_ranges() {
        let (changed, removed) = parse_hunk_ranges(
            "--- a/src/main.rs\n+++ b/src/main.rs\n@@ -10,2 +12,4 @@ fn main()\n",
        );
        assert_eq!(changed[&PathBuf::from("src/main.rs")][0].start_line, 12);
        assert_eq!(removed[&PathBuf::from("src/main.rs")][0].line_count, 2);
    }
}
