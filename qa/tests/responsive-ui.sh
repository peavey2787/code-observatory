#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

APP='crates/observatory-app/src/app.rs'
CHROME='crates/observatory-app/src/app/chrome.rs'
GUARDRAILS='crates/observatory-app/src/app/guardrails.rs'
OVERVIEW='crates/observatory-app/src/app/overview.rs'
IMPACT='crates/observatory-app/src/app/impact.rs'
EDITOR='crates/observatory-app/src/app/editor.rs'
WIDGETS='crates/observatory-app/src/widgets.rs'
OBSERVE='crates/observatory-app/src/app/observe/mod.rs'
SETTINGS_PANEL='crates/observatory-app/src/app/observe/settings_panel.rs'
GRAPH_TOOLBAR='crates/observatory-app/src/app/observe/graph_toolbar.rs'
LAYOUT='crates/observatory-app/src/app/observe/layout.rs'
CANVAS='crates/observatory-app/src/app/observe/canvas.rs'
CANVAS_BANDS='crates/observatory-app/src/app/observe/support/canvas_bands.rs'
TREE_LAYOUT='crates/observatory-app/src/app/observe/support/tree_layout.rs'
POPOUT='crates/observatory-app/src/app/observe/support/popout.rs'
SETTINGS='crates/observatory-project-state/src/settings.rs'
ENGINE='crates/observatory-engine/src/lib.rs'

for marker in overview-scroll impact-scroll review-scroll diff-page-scroll guardrails-scroll; do
  grep -Fq "$marker" "$APP"
done

grep -Fq '.with_min_inner_size([420.0, 520.0])' crates/observatory-app/src/main.rs
grep -Fq 'navigation_open' "$APP"
grep -Fq 'horizontal_wrapped' "$CHROME"
grep -Fq '● Live' "$CHROME"
grep -Fq 'if self.scanning' "$CHROME"
grep -Fq 'if !self.automatic_review_enabled' "$CHROME"
grep -Fq 'ui.button("Review now").clicked()' "$CHROME"
grep -Fq '&& !self.scanning' "$CHROME"
! grep -Fq 'add_enabled(' "$CHROME"

grep -Fq 'automatic_review' "$GUARDRAILS"
grep -Fq 'automatic_review_enabled' "$ENGINE"
grep -Fq 'self.scanning = true' crates/observatory-app/src/app/project.rs
grep -Fq 'observe-page-scroll' "$OBSERVE"
grep -Fq 'Customize colors' "$GRAPH_TOOLBAR"
grep -Fq 'Breadcrumbs' "$OBSERVE"
grep -Fq 'Graph view' "$OBSERVE"
grep -Fq 'ObserveColors' "$SETTINGS"

grep -Fq 'ui.available_width() >= 900.0' "$OBSERVE"
grep -Fq 'Filters and view settings' "$OBSERVE"
grep -Fq 'Actions' "$OBSERVE"
grep -Fq 'observe_breadcrumb_section' "$OBSERVE"
grep -Fq 'observe_graph_section' "$OBSERVE"
grep -Fq '.inner_margin(egui::Margin::same(12))' "$OBSERVE"
grep -Fq 'ui.set_width(content_width);' crates/observatory-app/src/app/observe/actions.rs
grep -Fq 'pub fn full_width_button' "$WIDGETS"

grep -Fq 'fitting_columns' "$LAYOUT"
grep -Fq 'nodes.chunks(columns)' "$LAYOUT"
grep -Fq 'wrap_text' "$LAYOUT"
grep -Fq 'canvas_bands::paint' "$CANVAS"
grep -Fq 'desired_canvas_height' "$CANVAS"
grep -Fq 'fit_layout_to_width' "$CANVAS"
! grep -Fq '560.0_f32' "$OBSERVE"
! grep -Fq 'Fit graph' "$OBSERVE"
grep -Fq 'Fit view' "$GRAPH_TOOLBAR"
grep -Fq 'Project root' "$GRAPH_TOOLBAR"
grep -Fq 'Expand all levels' "$GRAPH_TOOLBAR"
grep -Fq 'Re-align tree' "$GRAPH_TOOLBAR"
grep -Fq 'Pop out selected (' "$GRAPH_TOOLBAR"
grep -Fq 'show_viewport_immediate' "$POPOUT"
grep -Fq 'TREE_COLUMN_GAP' "$TREE_LAYOUT"
grep -Fq 'CursorIcon::Grab' "$CANVAS_BANDS"
grep -Fq 'ui.horizontal_wrapped(|ui|' "$GRAPH_TOOLBAR"
grep -Fq 'add_sized([88.0, 34.0], egui::Button::new("Zoom out"))' "$GRAPH_TOOLBAR"
grep -Fq 'add_sized([88.0, 34.0], egui::Button::new("Zoom in"))' "$GRAPH_TOOLBAR"
! grep -Fq 'raw_scroll_delta' "$CANVAS"
! grep -Fq 'wheel to zoom' "$CANVAS"

python3 - <<'PY'
from pathlib import Path
text = Path('crates/observatory-app/src/app/observe/mod.rs').read_text(encoding='utf-8')
filters = text.index('self.observe_top_sections')
breadcrumbs = text.index('self.observe_breadcrumb_section', filters)
graph = text.index('self.observe_graph_section', breadcrumbs)
if not filters < breadcrumbs < graph:
    raise SystemExit('Observe sections must be filters/actions, then breadcrumbs, then graph')
PY

grep -Fq 'pub fn scroll_page' "$WIDGETS"
grep -Fq 'pub fn responsive_grid' "$WIDGETS"
grep -Fq 'safe-editor-content-scroll' "$EDITOR"
grep -Fq 'git-diff-scroll' crates/observatory-app/src/app/diff.rs
grep -Fq 'ui.clip_rect().height()' crates/observatory-app/src/app/diff.rs
grep -Fq 'ScrollArea::both()' "$EDITOR"
grep -Fq '.desired_rows(desired_rows)' "$EDITOR"
grep -Fq 'responsive_grid(ui, 180.0, 4, &summary_cards' "$OVERVIEW"
grep -Fq 'responsive_grid(ui, 180.0, 4, &composition' "$OVERVIEW"
grep -Fq 'responsive_grid(ui, 180.0, 4, &impact_cards' "$IMPACT"
grep -Fq 'responsive_grid(ui, 220.0, 3, &access_modes' "$GUARDRAILS"
! grep -Fq 'ui.set_min_width(155.0)' "$WIDGETS"
! grep -Fq 'ui.set_min_width(150.0)' "$OVERVIEW"
! grep -Fq 'ui.set_min_width(190.0)' "$GUARDRAILS"

printf 'Responsive GUI behavior passed.\n'
