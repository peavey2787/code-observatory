#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

OBSERVE='crates/observatory-app/src/app/observe/mod.rs'
SETTINGS_PANEL='crates/observatory-app/src/app/observe/settings_panel.rs'
GRAPH_TOOLBAR='crates/observatory-app/src/app/observe/graph_toolbar.rs'
APP='crates/observatory-app/src/app.rs'
ACTIONS='crates/observatory-app/src/app/observe/actions.rs'
DEPTH_ACTIONS='crates/observatory-app/src/app/observe/support/depth_actions.rs'
HIDDEN_ITEMS='crates/observatory-app/src/app/observe/support/hidden_items.rs'
HIDDEN_NODES='crates/observatory-app/src/app/observe/support/hidden_nodes.rs'
MANAGEMENT='crates/observatory-app/src/app/observe/management.rs'
FILE_MANAGER='crates/observatory-app/src/app/observe/file_manager.rs'
CLIPBOARD='crates/observatory-app/src/app/observe/clipboard.rs'
SHELL_RUNNER='crates/observatory-app/src/app/observe/shell_runner.rs'
CANVAS='crates/observatory-app/src/app/observe/canvas.rs'
CANVAS_BANDS='crates/observatory-app/src/app/observe/support/canvas_bands.rs'
CANVAS_NODES='crates/observatory-app/src/app/observe/support/canvas_nodes.rs'
TREE_LAYOUT='crates/observatory-app/src/app/observe/support/tree_layout.rs'
POPOUT='crates/observatory-app/src/app/observe/support/popout.rs'
LAYOUT='crates/observatory-app/src/app/observe/layout.rs'
LAYOUT_TESTS='crates/observatory-app/src/app/observe/support/layout_tests.rs'
FILTERS='crates/observatory-app/src/app/observe/filters.rs'
FILTER_TESTS='crates/observatory-app/src/app/observe/support/filters_tests.rs'
MODEL='crates/observatory-app/src/app/observe/model.rs'
MODEL_TESTS='crates/observatory-app/src/app/observe/support/model_tests.rs'
INSPECT='crates/observatory-app/src/app/observe/inspect/mod.rs'
PALETTE='crates/observatory-app/src/app/observe/palette.rs'
CUSTOM='crates/observatory-app/src/app/observe/custom_categories.rs'
REVIEW='crates/observatory-app/src/app/review.rs'
SETTINGS='crates/observatory-project-state/src/settings.rs'
PATHS='crates/observatory-project-state/src/paths.rs'

for module in actions management file_manager clipboard reference_actions shell_runner filters layout custom_categories; do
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
grep -Fq 'Topology view mode' "$SETTINGS_PANEL"
grep -Fq 'Progressive tree' "$SETTINGS_PANEL"
grep -Fq 'expanded_directories' "$GRAPH_TOOLBAR"
grep -Fq 'Layers shown' "$SETTINGS_PANEL"
grep -Fq 'layers_shown: 1' "$SETTINGS"
grep -Fq 'Show connecting lines' "$SETTINGS_PANEL"
grep -Fq 'Show actions' "$SETTINGS_PANEL"
grep -Fq 'Expand all levels' "$GRAPH_TOOLBAR"
grep -Fq 'synchronize_observe_selection' "$OBSERVE"
grep -Fq 'show_connections' "$SETTINGS"
grep -Fq 'progressive_tree' "$SETTINGS"
grep -Fq 'show_actions_panel' "$SETTINGS"
grep -Fq 'ObserveVisibility' "$SETTINGS"
grep -Fq 'CustomFileCategory' "$SETTINGS"
grep -Fq 'DepthAppearance' "$SETTINGS"
grep -Fq 'Visible categories' "$FILTERS"
grep -Fq 'Only folders' "$FILTERS"
grep -Fq 'Only README files' "$FILTERS"
grep -Fq 'Only Rust and Cargo' "$FILTERS"
grep -Fq 'View hidden items' "$HIDDEN_ITEMS"
grep -Fq 'Show all nodes' "$HIDDEN_ITEMS"
grep -Fq 'Hidden items (' "$GRAPH_TOOLBAR"
grep -Fq 'Re-align tree' "$GRAPH_TOOLBAR"
grep -Fq 'Pop out selected (' "$GRAPH_TOOLBAR"
grep -Fq 'input.modifiers.ctrl' "$CANVAS_NODES"
grep -Fq 'toggle_multi_selection' "$CANVAS_NODES"
grep -Fq 'show_viewport_immediate' "$POPOUT"
grep -Fq 'selected_subgraph' "$MODEL"
grep -Fq 'selected_subgraph' "$MODEL"
grep -Fq 'Locked mode contains only the explicitly selected nodes' "$POPOUT"
grep -Fq 'hidden_nodes' crates/observatory-app/src/app/observe/support/popout_state.rs
grep -Fq 'Locked to selected items' "$POPOUT"
grep -Fq 'Unlocked · showing all visible items' "$POPOUT"
grep -Fq 'advance_expansion(EXPANSION_BATCH_SIZE)' "$POPOUT"
grep -Fq 'Cancel expansion' "$GRAPH_TOOLBAR"
grep -Fq 'layout_cache_key' "$CANVAS"
grep -Fq 'ObserveGraphCache' "$MODEL"
grep -Fq 'observe_graph_cache_key' "$OBSERVE"
grep -Fq 'projected_graph' "$POPOUT"
grep -Fq 'locked_popout_reuses_its_projected_graph_until_the_source_changes' "$MODEL_TESTS"
grep -Fq 'paint_clip' "$CANVAS"
grep -Fq 'visible_node_indices' "$CANVAS"
grep -Fq 'edge_indices_by_node' "$LAYOUT"
grep -Fq 'rendering_culls_nodes_outside_the_visible_logical_region' crates/observatory-app/src/app/observe/support/canvas_tests.rs
grep -Fq 'Button::new("Inspect")' "$CANVAS_NODES"
grep -Fq 'observe-inspect-scroll' "$INSPECT"
grep -Fq 'Summary and priority' "$INSPECT"
grep -Fq 'Evidence and metric configuration' "$INSPECT"
grep -Fq '.branch_offsets' "$CANVAS_BANDS"
grep -Fq '.entry(section_id.clone())' "$CANVAS_BANDS"
grep -Fq 'CursorIcon::Grab' "$CANVAS_BANDS"
grep -Fq 'anchor_node_id' "$TREE_LAYOUT"
grep -Fq 'resolve_vertical_positions' "$TREE_LAYOUT"
grep -Fq 'pending_center_branch' "$CANVAS"
grep -Fq 'manual_branch_offsets_move_only_the_target_section' "$LAYOUT_TESTS"
grep -Fq 'newest_branch_top_is_centered_in_the_visible_view' crates/observatory-app/src/app/observe/support/canvas_tests.rs
grep -Fq 'hidden_nodes::hide' "$CANVAS_NODES"
grep -Fq 'observe-node-main' "$CANVAS_NODES"
grep -Fq 'observe-node-lower' "$CANVAS_NODES"
grep -Fq 'Hide this node immediately' "$CANVAS_NODES"
grep -Fq 'hide_descendants' "$HIDDEN_NODES"
grep -Fq 'LEAF DEPTH' "$CANVAS_BANDS"
grep -Fq 'folder_path' "$SETTINGS"
grep -Fq 'Custom file groups' "$CUSTOM"
grep -Fq 'Add custom file group' "$CUSTOM"
grep -Fq 'Exact file names' "$CUSTOM"
grep -Fq 'custom_category_matches' "$PALETTE"
grep -Fq 'palette::sort_rank' "$LAYOUT"
grep -Fq 'filters::apply' "$OBSERVE"
grep -Fq 'force_visible_path' "$REVIEW"
grep -Fq 'expanded_directories.insert' "$REVIEW"
grep -Fq 'ObserveSelection::Depth' "$CANVAS_BANDS"
grep -Fq 'Background color' "$DEPTH_ACTIONS"
grep -Fq 'Reset depth appearance' "$DEPTH_ACTIONS"
grep -Fq 'Folder-scoped depth background' "$DEPTH_ACTIONS"
grep -Fq 'double_clicked()' "$CANVAS_NODES"
grep -Fq 'state.pending_open_file' "$CANVAS_NODES"

grep -Fq 'wrap_text(&node.label' "$LAYOUT"
grep -Fq 'painter.with_clip_rect' "$CANVAS_NODES"
grep -Fq 'long_unbroken_names_wrap_instead_of_escaping_nodes' "$LAYOUT_TESTS"
grep -Fq 'folders_and_readmes_are_grouped_first_at_every_depth' "$LAYOUT_TESTS"
grep -Fq 'responsive_levels_wrap_to_the_available_width' "$LAYOUT_TESTS"
grep -Fq 'child_branches_open_to_the_right_and_stack_by_parent' "$LAYOUT_TESTS"
grep -Fq 'explicit_hidden_node_overrides_force_visible_path' "$FILTER_TESTS"
grep -Fq 'sectioned_topology_drops_only_the_hidden_parent_section' "$FILTER_TESTS"
grep -Fq 'toggling_a_directory_twice_expands_then_collapses_its_branch' "$MODEL_TESTS"
grep -Fq 'closing_a_branch_removes_only_that_folder_and_its_descendants' "$MODEL_TESTS"
grep -Fq 'Close this branch' "$CANVAS_BANDS"
grep -Fq 'canvas_bands::paint' "$CANVAS"
! grep -Fq 'Drag to pan' "$CANVAS"
! grep -Fq 'clamp(1, 64)' "$CANVAS"
! grep -Fq '.range(1..=64)' "$OBSERVE"

grep -Fq 'pub fn full_width_button' crates/observatory-app/src/widgets.rs
grep -Fq 'widgets::full_width_button(ui, "Open in editor")' "$ACTIONS"
grep -Fq '.inner_margin(egui::Margin::same(12))' "$OBSERVE"

printf 'Observe actions, independent branch layout, hide controls, and branch navigation passed.\n'
