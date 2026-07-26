#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

FILE_MANAGER='crates/observatory-app/src/app/observe/file_manager.rs'
ACTIONS='crates/observatory-app/src/app/observe/actions.rs'
APP='crates/observatory-app/src/app.rs'

# These checks protect the exact two compiler failures reported by the Linux build.
grep -Fq 'path::{Component, Path, PathBuf}' "$FILE_MANAGER"
grep -Fq 'Some(Component::Normal(_))' "$FILE_MANAGER"
grep -Fq 'pub(crate) fn poll_observe_clipboard' "$ACTIONS"
grep -Fq 'self.poll_observe_clipboard(context);' "$APP"

printf 'Reported compile-regression checks passed.\n'
