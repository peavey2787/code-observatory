#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

APP='crates/observatory-app/src/app.rs'
PROJECT='crates/observatory-app/src/app/project.rs'
PICKER='crates/observatory-app/src/app/project_picker.rs'
CHROME='crates/observatory-app/src/app/chrome.rs'
WORKSPACE='Cargo.toml'

[[ -f "$PICKER" ]] || {
  printf 'Missing isolated project picker module.\n' >&2
  exit 1
}

grep -Fq 'code-observatory-project-picker' "$PICKER"
grep -Fq 'thread::Builder::new()' "$PICKER"
grep -Fq 'try_recv()' "$PICKER"
grep -Fq 'request_repaint()' "$PICKER"
grep -Fq 'self.poll_project_picker();' "$APP"
grep -Fq 'self.open_project_picker(context);' "$APP"
grep -Fq 'self.open_project_picker(context);' "$CHROME"
grep -Fq 'self.open_project_picker(ui.ctx());' "$CHROME"
grep -Fq 'warnings = "deny"' "$WORKSPACE"

if grep -R --line-number --fixed-strings 'pick_folder()' \
  crates/observatory-app/src/app.rs \
  crates/observatory-app/src/app/chrome.rs \
  crates/observatory-app/src/app/project.rs; then
  printf 'The native folder browser must never run on the GUI thread.\n' >&2
  exit 1
fi

[[ "$(grep -R --line-number --fixed-strings 'pick_folder()' crates/observatory-app/src | wc -l)" -eq 1 ]] || {
  printf 'Expected exactly one native folder-browser call in the isolated worker.\n' >&2
  exit 1
}

if grep -R --line-number -E 'Stroke::new\([[:space:]]*[0-9]+\.[0-9]+([,)])' \
  crates/observatory-app/src; then
  printf 'Stroke widths must use explicit f32 literals.\n' >&2
  exit 1
fi

if grep -R --line-number --fixed-strings 'horizontal_rule' crates/observatory-app/src; then
  printf 'Unused horizontal_rule helper returned.\n' >&2
  exit 1
fi

printf 'Startup responsiveness and warning policy checks passed.\n'
