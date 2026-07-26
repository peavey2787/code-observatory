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
SETTINGS='crates/observatory-project-state/src/settings.rs'
ENGINE='crates/observatory-engine/src/lib.rs'

for marker in overview-scroll impact-scroll review-scroll guardrails-scroll; do
  grep -Fq "$marker" "$APP"
done

grep -Fq '.with_min_inner_size([720.0, 520.0])' crates/observatory-app/src/main.rs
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
grep -Fq 'observe-responsive-scroll' "$OBSERVE"
grep -Fq 'Customize colors' "$OBSERVE"
grep -Fq 'breadcrumbs::show' "$OBSERVE"
grep -Fq 'ObserveColors' "$SETTINGS"

grep -Fq 'let right_padding = 12.0_f32;' "$OBSERVE"
grep -Fq 'let bottom_padding = 12.0_f32;' "$OBSERVE"
grep -Fq '.inner_margin(egui::Margin::same(12))' "$OBSERVE"
grep -Fq 'ui.set_width(content_width);' crates/observatory-app/src/app/observe/actions.rs
grep -Fq 'pub fn full_width_button' "$WIDGETS"

grep -Fq 'pub fn scroll_page' "$WIDGETS"
grep -Fq 'pub fn responsive_grid' "$WIDGETS"
grep -Fq 'safe-editor-content-scroll' "$EDITOR"
grep -Fq 'ScrollArea::both()' "$EDITOR"
grep -Fq '.desired_rows(desired_rows)' "$EDITOR"
grep -Fq 'responsive_grid(ui, 180.0, 4, &summary_cards' "$OVERVIEW"
grep -Fq 'responsive_grid(ui, 180.0, 4, &composition' "$OVERVIEW"
grep -Fq 'responsive_grid(ui, 180.0, 4, &impact_cards' "$IMPACT"
grep -Fq 'responsive_grid(ui, 220.0, 3, &access_modes' "$GUARDRAILS"
! grep -Fq 'ui.set_min_width(155.0)' "$WIDGETS"
! grep -Fq 'ui.set_min_width(150.0)' "$OVERVIEW"
! grep -Fq 'ui.set_min_width(190.0)' "$GUARDRAILS"

python3 - <<'PY'
from pathlib import Path

root = Path('.')
topology = (root / 'crates/observatory-app/src/app/observe/topology.rs').read_text()
dependencies = (root / 'crates/observatory-app/src/app/observe/dependencies.rs').read_text()
symbols = (root / 'crates/observatory-app/src/app/observe/symbols.rs').read_text()

required = [
    ('topology horizontal sibling placement', 'x: index as f32 * 250.0', topology),
    ('topology vertical depth placement', 'y: level as f32 * 104.0', topology),
    ('dependency horizontal sibling placement', 'x: *index as f32 * 250.0', dependencies),
    ('dependency vertical depth placement', 'y: *level as f32 * 108.0', dependencies),
    ('symbol vertical containment placement', '(level + 1) as f32 * 108.0', symbols),
]
for description, marker, text in required:
    if marker not in text:
        raise SystemExit(f'missing {description}')
PY

printf 'Responsive GUI behavior passed.\n'
