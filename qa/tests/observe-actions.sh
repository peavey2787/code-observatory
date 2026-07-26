#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

OBSERVE='crates/observatory-app/src/app/observe/mod.rs'
APP='crates/observatory-app/src/app.rs'
ACTIONS='crates/observatory-app/src/app/observe/actions.rs'
MANAGEMENT='crates/observatory-app/src/app/observe/management.rs'
FILE_MANAGER='crates/observatory-app/src/app/observe/file_manager.rs'
CLIPBOARD='crates/observatory-app/src/app/observe/clipboard.rs'
SHELL_RUNNER='crates/observatory-app/src/app/observe/shell_runner.rs'
CANVAS='crates/observatory-app/src/app/observe/canvas.rs'
SETTINGS='crates/observatory-project-state/src/settings.rs'
PATHS='crates/observatory-project-state/src/paths.rs'

for module in actions management file_manager clipboard reference_actions shell_runner; do
  [[ -f "crates/observatory-app/src/app/observe/$module.rs" ]]
done
[[ ! -e crates/observatory-app/src/app/observe/inspector.rs ]]
! grep -Rqs 'Inspector' crates/observatory-app/src/app/observe docs/spec

grep -Fq 'Selection actions' "$ACTIONS"
grep -Fq 'Hide panel' "$ACTIONS"
grep -Fq 'Open in editor' "$ACTIONS"
grep -Fq 'Copy file contents' "$ACTIONS"
grep -Fq 'Copy all text files' "$ACTIONS"
grep -Fq 'Copy folder listing' "$ACTIONS"
grep -Fq 'Reveal in file manager' "$ACTIONS"
grep -Fq 'mod shell_runner;' "$OBSERVE"
grep -Fq 'Run shell script' "$ACTIONS"
grep -Fq 'Only files ending in .sh' "$SHELL_RUNNER"
grep -Fq 'x-terminal-emulator' "$SHELL_RUNNER"
grep -Fq 'checked_source' "$SHELL_RUNNER"
grep -Fq 'File management' "$MANAGEMENT"
grep -Fq 'Move to Observatory Trash' "$MANAGEMENT"
grep -Fq 'Undo last trash move' "$MANAGEMENT"
grep -Fq 'Paste here' "$MANAGEMENT"
grep -Fq 'Refusing to overwrite existing path' "$FILE_MANAGER"
grep -Fq 'operation_lease' "$FILE_MANAGER"
grep -Fq 'let _lease = self.operation_lease(&root)?;' "$FILE_MANAGER"
grep -Fq 'paths.trash' "$FILE_MANAGER"
grep -Fq 'pub trash: PathBuf' "$PATHS"
! grep -Eq 'remove_file|remove_dir|remove_dir_all' "$FILE_MANAGER"

grep -Fq 'code-observatory-clipboard-export' "$CLIPBOARD"
grep -Fq 'MAX_CLIPBOARD_BYTES' "$CLIPBOARD"
grep -Fq 'Clipboard export worker' "$CLIPBOARD"
grep -Fq 'self.poll_observe_clipboard(context);' "$APP"
! grep -Fq 'self.poll_observe_clipboard(ui.ctx());' "$OBSERVE"

grep -Fq 'Filters and view settings' "$OBSERVE"
grep -Fq '.default_open(false)' "$OBSERVE"
grep -Fq 'Expand folders in place and keep previous levels visible' "$OBSERVE"
grep -Fq 'Show connecting lines' "$OBSERVE"
grep -Fq 'Show selection actions panel' "$OBSERVE"
grep -Fq 'Expand all levels' "$OBSERVE"
grep -Fq 'synchronize_observe_selection' "$OBSERVE"
grep -Fq 'self.observe.focus_path = std::path::PathBuf::new();' "$OBSERVE"
grep -Fq 'show_connections' "$SETTINGS"
grep -Fq 'expand_in_place' "$SETTINGS"
grep -Fq 'show_actions_panel' "$SETTINGS"
grep -Fq 'state.settings.observe.show_connections' "$CANVAS"
grep -Fq 'state.settings.observe.expand_in_place' "$CANVAS"
grep -Fq 'node_response.double_clicked()' "$CANVAS"
grep -Fq 'state.pending_open_file' "$CANVAS"
! grep -Rqs 'Button::new.*\.wrap()' crates/observatory-app/src/app/observe

printf 'Observe actions and progressive navigation passed.\n'
