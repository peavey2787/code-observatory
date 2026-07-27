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
LAYOUT='crates/observatory-app/src/app/observe/layout.rs'
FILTERS='crates/observatory-app/src/app/observe/filters.rs'
SETTINGS='crates/observatory-project-state/src/settings.rs'
PATHS='crates/observatory-project-state/src/paths.rs'

for module in actions management file_manager clipboard reference_actions shell_runner filters layout; do
  [[ -f "crates/observatory-app/src/app/observe/$module.rs" ]]
done
[[ ! -e crates/observatory-app/src/app/observe/inspector.rs ]]
! grep -Rqs 'Inspector' crates/observatory-app/src/app/observe docs/spec

grep -Fq 'RichText::new("Actions")' "$ACTIONS"
grep -Fq 'scroll_content: bool' "$ACTIONS"
grep -Fq 'Hide actions' "$ACTIONS"
grep -Fq 'Open in editor' "$ACTIONS"
grep -Fq 'Copy file contents' "$ACTIONS"
grep -Fq 'Copy all files as text' "$ACTIONS"
! grep -Fq 'Copy all text files' "$ACTIONS"
grep -Fq 'binary content encoded as hexadecimal' "$CLIPBOARD"
grep -Fq 'Copied all {copied} files' "$CLIPBOARD"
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
grep -Fq 'Topology view mode' "$OBSERVE"
grep -Fq 'Progressive tree' "$OBSERVE"
grep -Fq 'self.observe.settings.observe.depth = 1;' "$OBSERVE"
grep -Fq 'Show connecting lines' "$OBSERVE"
grep -Fq 'Show actions' "$OBSERVE"
grep -Fq 'Expand all levels' "$OBSERVE"
grep -Fq 'synchronize_observe_selection' "$OBSERVE"
grep -Fq 'self.observe.focus_path = std::path::PathBuf::new();' "$OBSERVE"
grep -Fq 'show_connections' "$SETTINGS"
grep -Fq 'progressive_tree' "$SETTINGS"
grep -Fq 'show_actions_panel' "$SETTINGS"
grep -Fq 'ObserveVisibility' "$SETTINGS"
grep -Fq 'Visible categories' "$FILTERS"
grep -Fq 'Hide or restore every color-coded node category.' "$FILTERS"
grep -Fq 'filters::apply' "$OBSERVE"
grep -Fq 'state.settings.observe.show_connections' "$CANVAS"
grep -Fq 'state.settings.observe.progressive_tree' "$CANVAS"
grep -Fq 'VisualNodeKind::Project | VisualNodeKind::Directory' "$CANVAS"
grep -Fq 'next_progressive_depth' "$CANVAS"
grep -Fq 'state.progressive_path = path.clone();' "$CANVAS"
grep -Fq 'progressive_clicks_replace_stale_deeper_levels' "$CANVAS"
grep -Fq 'progressive_parent_path' crates/observatory-app/src/app/observe/topology.rs
grep -Fq 'changing_a_branch_replaces_the_next_level_parent' crates/observatory-app/src/app/observe/topology.rs
grep -Fq 'depth.saturating_sub(1)' crates/observatory-app/src/app/observe/topology.rs
grep -Fq 'depth_one_shows_only_the_project_root' crates/observatory-app/src/app/observe/topology.rs
grep -Fq 'node_response.double_clicked()' "$CANVAS"
grep -Fq 'state.pending_open_file' "$CANVAS"

grep -Fq 'wrap_text(&node.label' "$LAYOUT"
grep -Fq 'wrap_text(&node.label, label_characters, 12)' "$LAYOUT"
grep -Fq 'painter.with_clip_rect' "$CANVAS"
grep -Fq 'let text_scale = state.zoom;' "$CANVAS"
grep -Fq 'long_unbroken_names_wrap_instead_of_escaping_nodes' "$LAYOUT"
grep -Fq 'responsive_levels_wrap_to_the_available_width' "$LAYOUT"
grep -Fq 'Depth {}' "$LAYOUT"
grep -Fq 'paint_depth_bands' "$CANVAS"
grep -Fq 'Color32::from_rgba_unmultiplied' "$CANVAS"

grep -Fq 'pub fn full_width_button' crates/observatory-app/src/widgets.rs
grep -Fq 'widgets::full_width_button(ui, "Open in editor")' "$ACTIONS"
grep -Fq '.inner_margin(egui::Margin::same(12))' "$OBSERVE"
! grep -Fq 'Expand folders in place and keep previous levels visible' "$OBSERVE"

printf 'Observe actions, filters, and progressive navigation passed.\n'
