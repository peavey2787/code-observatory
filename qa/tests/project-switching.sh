#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

GIT_LIB='crates/observatory-git/src/lib.rs'
PROJECT='crates/observatory-app/src/app/project.rs'
AUDIT_CACHE='crates/observatory-app/src/app/audit_cache.rs'
APP='crates/observatory-app/src/app.rs'
DIFF='crates/observatory-app/src/app/diff.rs'
STATE_PATHS='crates/observatory-project-state/src/paths.rs'

grep -Fq 'rev-parse", "--show-toplevel' "$GIT_LIB"
grep -Fq 'worktree_root == selected_root' "$GIT_LIB"
! grep -Fq 'rev-parse", "--git-dir' "$GIT_LIB"
grep -Fq 'nested_non_repository_does_not_inherit_parent_git_state' "$GIT_LIB"

grep -Fq 'belongs_to_open_project' "$PROJECT"
grep -Fq 'self.snapshot = None;' "$PROJECT"
grep -Fq 'self.observe = ObserveState::from_settings(project_settings);' "$PROJECT"
grep -Fq 'self.observe_popout = None;' "$PROJECT"
grep -Fq 'self.topology_cache = Default::default();' "$PROJECT"
grep -Fq 'self.alert_search.clear();' "$PROJECT"
grep -Fq 'snapshot.root.display()' "$AUDIT_CACHE"
grep -Fq 'different_projects_have_distinct_state_directories' "$STATE_PATHS"

grep -Fq 'diff-page-scroll' "$APP"
grep -Fq 'ui.clip_rect().height()' "$DIFF"
grep -Fq '.max_height(viewer_height)' "$DIFF"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
PARENT="$TMP_DIR/parent"
NESTED="$PARENT/unrelated-project"
OWN="$TMP_DIR/own-project"
mkdir -p "$NESTED" "$OWN"
git init --quiet "$PARENT"
git init --quiet "$OWN"

PARENT_TOP="$(git -C "$NESTED" rev-parse --show-toplevel)"
OWN_TOP="$(git -C "$OWN" rev-parse --show-toplevel)"
NESTED_CANONICAL="$(cd -- "$NESTED" && pwd -P)"
OWN_CANONICAL="$(cd -- "$OWN" && pwd -P)"
[[ "$PARENT_TOP" != "$NESTED_CANONICAL" ]]
[[ "$OWN_TOP" == "$OWN_CANONICAL" ]]

printf 'Project switching and Git ownership passed.\n'
